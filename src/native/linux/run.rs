use std::cell::RefCell;
use std::ffi::{c_int, c_void, CStr};
use std::rc::Rc;
use std::sync::mpsc;

use crate::agent;
use crate::engine;
use crate::json;
use crate::model::ActiveSurface;
use crate::net;
use crate::store;

use super::ffi::{
    cairo_image_surface_get_height, cairo_image_surface_get_width, cairo_surface_destroy,
    cairo_surface_write_to_png, g_error_free, g_free, g_object_unref, g_signal_connect_data,
    g_object_ref, g_timeout_add, gtk_box_new,
    gdk_display_get_default, gdk_display_get_default_seat, gdk_event_free, gdk_event_new,
    gdk_seat_get_pointer, gdk_window_get_origin, gtk_box_pack_start, gtk_container_add,
    gtk_init, gtk_main, gtk_main_quit, gtk_widget_event, gtk_widget_get_scale_factor,
    gtk_widget_get_window, gtk_widget_grab_focus,
    gtk_stack_add_named, gtk_stack_new, gtk_widget_hide, gtk_widget_set_size_request,
    gtk_widget_show_all, gtk_window_new, gtk_window_set_default_size, gtk_window_set_title,
    jsc_value_to_string, webkit_javascript_result_get_js_value,
    webkit_navigation_action_get_request, webkit_navigation_policy_decision_get_navigation_action,
    webkit_policy_decision_ignore, webkit_uri_request_get_uri, webkit_web_context_new_ephemeral,
    webkit_web_view_can_go_back, webkit_web_view_can_go_forward,
    webkit_web_view_evaluate_javascript, webkit_web_view_evaluate_javascript_finish,
    webkit_settings_set_enable_media_stream, webkit_settings_set_enable_mediasource,
    webkit_settings_set_media_playback_requires_user_gesture, webkit_web_view_get_settings,
    webkit_web_view_get_snapshot, webkit_web_view_get_snapshot_finish, webkit_web_view_get_title,
    webkit_web_view_get_uri, webkit_web_view_new, webkit_web_view_new_with_context,
    GTK_ORIENTATION_HORIZONTAL, GTK_ORIENTATION_VERTICAL,
    WEBKIT_POLICY_DECISION_TYPE_NAVIGATION_ACTION,
};
use super::shell::{cstr, eval_js, make_ui_wv, NativeShell};
use super::sync::sync_ui;

pub(super) extern "C" fn on_ipc(_manager: *mut c_void, js_result: *mut c_void, user_data: *mut c_void) {
    let cell = unsafe { &*(user_data as *const RefCell<NativeShell>) };
    // WebKitGTK 4.1 script-message-received passes a
    // WebKitJavascriptResult; unwrap it to the JSCValue first.
    // Reading it as a JSCValue directly fails the JSC_IS_VALUE
    // assertion and every UI click dies silently.
    let msg = unsafe {
        let value = webkit_javascript_result_get_js_value(js_result);
        if value.is_null() {
            return;
        }
        let ptr = jsc_value_to_string(value);
        if ptr.is_null() {
            return;
        }
        let s = CStr::from_ptr(ptr).to_string_lossy().to_string();
        g_free(ptr as *mut c_void);
        s
    };
    if std::env::var_os("CARIIN_DEBUG").is_some() {
        eprintln!("[dbg] ipc {msg}");
    }
    let mut shell = cell.borrow_mut();
    let _ = engine::apply_intent(&mut shell.state, &msg);
    sync_ui(&mut shell);
}

extern "C" fn on_load_finished(wv: *mut c_void, event: c_int, user_data: *mut c_void) {
    
    let cell = unsafe { &*(user_data as *const RefCell<NativeShell>) };
    let mut shell = cell.borrow_mut();
    unsafe {
        let uri_ptr = webkit_web_view_get_uri(wv);
        let title_ptr = webkit_web_view_get_title(wv);
        let url = if uri_ptr.is_null() { String::new() } else { CStr::from_ptr(uri_ptr).to_string_lossy().to_string() };
        let title = if title_ptr.is_null() { String::new() } else { CStr::from_ptr(title_ptr).to_string_lossy().to_string() };
        if std::env::var_os("CARIIN_DEBUG").is_some() { eprintln!("[dbg] load-changed event={event} uri={url} title={title}"); }
        let can_back = webkit_web_view_can_go_back(wv) != 0;
        let can_forward = webkit_web_view_can_go_forward(wv) != 0;
        if !url.is_empty() && url != "cariin://newtab" {
            shell.last_loaded_url = url.clone();
        }
        let active_id = shell.state.active_tab_id.clone();
        if let Some(tab) = shell.state.tabs.iter_mut().find(|t| t.id == active_id) {
            if !url.is_empty() && tab.url != "cariin://newtab" { tab.url = url; }
            if !title.is_empty() && tab.url != "cariin://newtab" { tab.title = title; }
            tab.can_back = can_back;
            tab.can_forward = can_forward;
        }
    }
    sync_ui(&mut shell);
}


// The split view holds the agent tab (or a user split tab): its
// navigations update that tab, never the user's active tab.
extern "C" fn on_split_load_finished(wv: *mut c_void, event: c_int, user_data: *mut c_void) {
    let cell = unsafe { &*(user_data as *const RefCell<NativeShell>) };
    let mut shell = cell.borrow_mut();
    unsafe {
        let uri_ptr = webkit_web_view_get_uri(wv);
        let title_ptr = webkit_web_view_get_title(wv);
        let url = if uri_ptr.is_null() { String::new() } else { CStr::from_ptr(uri_ptr).to_string_lossy().to_string() };
        let title = if title_ptr.is_null() { String::new() } else { CStr::from_ptr(title_ptr).to_string_lossy().to_string() };
        if std::env::var_os("CARIIN_DEBUG").is_some() { eprintln!("[dbg] split load-changed event={event} uri={url} title={title}"); }
        if url.contains("://") && url != "about:blank" {
            // Record before sync so sync does not reload the page
            // the split view just navigated to on its own.
            shell.last_split_url = url.clone();
            let can_back = webkit_web_view_can_go_back(wv) != 0;
            let can_forward = webkit_web_view_can_go_forward(wv) != 0;
            if let Some(split_id) = shell.state.split_tab_id.clone() {
                if let Some(tab) = shell.state.tabs.iter_mut().find(|t| t.id == split_id) {
                    if tab.url != "cariin://newtab" {
                        tab.url = url;
                        if !title.is_empty() { tab.title = title; }
                    }
                    tab.can_back = can_back;
                    tab.can_forward = can_forward;
                }
            }
        }
    }
    sync_ui(&mut shell);
}

extern "C" fn on_web_process_terminated(wv: *mut c_void, reason: c_int, user_data: *mut c_void) {
    eprintln!("[dbg] web-process-terminated reason={reason}");
    // A dead web process must not take the shell down with it: note
    // it, keep the window alive, later agent commands error plainly.
    let cell = unsafe { &*(user_data as *const RefCell<NativeShell>) };
    let mut shell = cell.borrow_mut();
    shell.state.status_notice = "Web process terminated; reload the page".into();
    if wv == shell.split_wv {
        shell.last_split_url.clear();
    } else {
        shell.last_loaded_url.clear();
    }
    sync_ui(&mut shell);
}

extern "C" fn on_decide_policy(
    _wv: *mut c_void,
    decision: *mut c_void,
    decision_type: c_int,
    user_data: *mut c_void,
) -> c_int {
    if decision_type != WEBKIT_POLICY_DECISION_TYPE_NAVIGATION_ACTION {
        return 0;
    }
    let cell = unsafe { &*(user_data as *const RefCell<NativeShell>) };
    let uri = unsafe {
        let action = webkit_navigation_policy_decision_get_navigation_action(decision);
        if action.is_null() { return 0; }
        let req = webkit_navigation_action_get_request(action);
        if req.is_null() { return 0; }
        let ptr = webkit_uri_request_get_uri(req);
        if ptr.is_null() { return 0; }
        CStr::from_ptr(ptr).to_string_lossy().to_string()
    };
    let domain = net::extract_domain(&uri);
    let mut shell = cell.borrow_mut();
    let blocker_on = shell.state.active_profile().is_some_and(|p| p.blocker_enabled);
    if net::is_blocked_domain(&domain, blocker_on, &shell.state.paused_blocker_domains)
        || net::is_focus_blocked(&domain, shell.state.focus.active, &shell.state.focus.blocked_domains)
    {
        shell.state.total_blocked += 1;
        shell.state.status_notice = format!("Blocked by WebKitGTK policy: {domain}");
        unsafe { webkit_policy_decision_ignore(decision); }
        sync_ui(&mut shell);
        return 1;
    }
    0
}

extern "C" fn on_destroy(_w: *mut c_void, _d: *mut c_void) {
    unsafe { gtk_main_quit(); }
}

extern "C" fn on_initial_sync(user_data: *mut c_void) -> c_int {
    let cell = unsafe { &*(user_data as *const RefCell<NativeShell>) };
    let mut shell = cell.borrow_mut();
    sync_ui(&mut shell);
    0
}

struct PageEvalCtx {
    shell_ptr: *mut c_void,
    reply: mpsc::Sender<String>,
}

struct PageClickCtx {
    reply: mpsc::Sender<String>,
    cursor: bool,
    trusted: bool,
    wv: usize,
    index: usize,
    x: f64,
    y: f64,
}

struct EvalCtx {
    reply: mpsc::Sender<String>,
    script: String,
    retried: bool,
}

struct ShellClickCtx {
    shell_ptr: *mut c_void,
    cmd: String,
    reply: mpsc::Sender<String>,
}

struct ScreenshotCtx {
    path: String,
    reply: mpsc::Sender<String>,
}

#[repr(C)]
struct GError {
    domain: u32,
    code: c_int,
    message: *mut std::ffi::c_char,
}

fn gerror_message(err: *mut c_void) -> String {
    if err.is_null() {
        return "unknown error".into();
    }
    unsafe {
        let e = &*(err as *const GError);
        let msg = if e.message.is_null() {
            "unknown error".to_string()
        } else {
            CStr::from_ptr(e.message).to_string_lossy().to_string()
        };
        g_error_free(err);
        msg
    }
}


// WebKitGTK 4.1 evaluate_javascript_finish returns a JSCValue
// directly (transfer full), unlike script-message-received which
// still passes a WebKitJavascriptResult: stringify the value,
// then unref it as a GObject. Treating it as a JavascriptResult
// fails the JSC_IS_VALUE assertion and crashes the shell.
fn js_result_string(value: *mut c_void) -> Option<String> {
    if value.is_null() {
        return None;
    }
    unsafe {
        let ptr = jsc_value_to_string(value);
        let out = if ptr.is_null() {
            None
        } else {
            let text = CStr::from_ptr(ptr).to_string_lossy().to_string();
            g_free(ptr as *mut c_void);
            Some(text)
        };
        g_object_unref(value);
        out
    }
}

extern "C" fn on_eval_js_done(wv: *mut c_void, res: *mut c_void, user_data: *mut c_void) {
    let ctx = unsafe { Box::from_raw(user_data as *mut EvalCtx) };
    let mut err: *mut c_void = std::ptr::null_mut();
    let val = unsafe { webkit_web_view_evaluate_javascript_finish(wv, res, &mut err) };
    if !err.is_null() {
        if !val.is_null() {
            unsafe { g_object_unref(val) };
        }
        let msg = gerror_message(err);
        if !ctx.retried && (msg.contains("SyntaxError") || msg.contains("Unexpected")) {
            let retry = Box::new(EvalCtx { reply: ctx.reply, script: ctx.script.clone(), retried: true });
            let cs = cstr(&agent::eval_wrap_js_fallback(&ctx.script));
            unsafe {
                webkit_web_view_evaluate_javascript(
                    wv,
                    cs.as_ptr(),
                    -1,
                    std::ptr::null(),
                    std::ptr::null(),
                    std::ptr::null_mut(),
                    on_eval_js_done as *const c_void,
                    Box::into_raw(retry) as *mut c_void,
                );
            }
            return;
        }
        let _ = ctx.reply.send(format!(r#"{{"ok":false,"error":{}}}"#, json::escape(&msg)));
        return;
    }
    let raw = match js_result_string(val) {
        Some(raw) => raw,
        None => {
            let _ = ctx.reply.send(r#"{"ok":true,"result":null}"#.into());
            return;
        }
    };
    // Direct-embed wrap only parses expression scripts; a syntax
    // error means a statement script, retry once through eval().
    if !ctx.retried && raw.contains("\"ok\":false") && (raw.contains("SyntaxError") || raw.contains("Unexpected")) {
        let retry = Box::new(EvalCtx { reply: ctx.reply, script: ctx.script.clone(), retried: true });
        let cs = cstr(&agent::eval_wrap_js_fallback(&ctx.script));
        unsafe {
            webkit_web_view_evaluate_javascript(
                wv,
                cs.as_ptr(),
                -1,
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null_mut(),
                on_eval_js_done as *const c_void,
                Box::into_raw(retry) as *mut c_void,
            );
        }
        return;
    }
    if json::parse(&raw).is_some() {
        let _ = ctx.reply.send(raw);
    } else {
        let _ = ctx
            .reply
            .send(format!(r#"{{"ok":true,"result":{}}}"#, json::escape(&raw)));
    }
}

extern "C" fn on_screenshot_done(wv: *mut c_void, res: *mut c_void, user_data: *mut c_void) {
    let ctx = unsafe { Box::from_raw(user_data as *mut ScreenshotCtx) };
    let mut err: *mut c_void = std::ptr::null_mut();
    let surface = unsafe { webkit_web_view_get_snapshot_finish(wv, res, &mut err) };
    if !err.is_null() || surface.is_null() {
        let msg = gerror_message(err);
        let _ = ctx.reply.send(format!(r#"{{"ok":false,"error":{}}}"#, json::escape(&msg)));
        return;
    }
    let (width, height, status) = unsafe {
        let w = cairo_image_surface_get_width(surface);
        let h = cairo_image_surface_get_height(surface);
        let cs = cstr(&ctx.path);
        let st = cairo_surface_write_to_png(surface, cs.as_ptr());
        cairo_surface_destroy(surface);
        (w, h, st)
    };
    if status != 0 {
        let _ = ctx.reply.send(format!(
            r#"{{"ok":false,"error":{}}}"#,
            json::escape(&format!("cannot write PNG to {}", ctx.path))
        ));
        return;
    }
    let bytes = std::fs::metadata(&ctx.path).map(|m| m.len()).unwrap_or(0);
    let _ = ctx.reply.send(format!(
        r#"{{"ok":true,"path":{},"width":{},"height":{},"bytes":{}}}"#,
        json::escape(&ctx.path),
        width,
        height,
        bytes
    ));
}

extern "C" fn on_page_js_done(wv: *mut c_void, res: *mut c_void, user_data: *mut c_void) {
    let ctx = unsafe { Box::from_raw(user_data as *mut PageEvalCtx) };
    let mut err: *mut c_void = std::ptr::null_mut();
    let val = unsafe { webkit_web_view_evaluate_javascript_finish(wv, res, &mut err) };
    if !err.is_null() {
        unsafe {
            g_error_free(err);
            if !val.is_null() { g_object_unref(val); }
        }
        let _ = ctx.reply.send(r#"{"ok":false,"error":"page script error"}"#.into());
        return;
    }
    if val.is_null() {
        let _ = ctx.reply.send(r#"{"ok":false,"error":"empty page result"}"#.into());
        return;
    }
    let raw = match js_result_string(val) {
        Some(raw) => raw,
        None => {
            let _ = ctx.reply.send(r#"{"ok":false,"error":"null page string"}"#.into());
            return;
        }
    };
    match agent::parse_page_items(&raw) {
        Ok(items) => {
            let resp = agent::format_page_response(&items);
            let cell = unsafe { &*(ctx.shell_ptr as *const RefCell<NativeShell>) };
            let mut shell = cell.borrow_mut();
            shell.page_refs = items;
            let _ = ctx.reply.send(resp);
        }
        Err(e) => {
            let _ = ctx.reply.send(format!(r#"{{"ok":false,"error":{}}}"#, json::escape(&e)));
        }
    }
}

// GdkEventType values (gdktypes.h).
const GDK_MOTION_NOTIFY: c_int = 3;
const GDK_BUTTON_PRESS: c_int = 4;
const GDK_BUTTON_RELEASE: c_int = 7;
const GDK_BUTTON1_MASK: u32 = 1 << 8;

#[repr(C)]
struct GdkEventButton {
    event_type: c_int,
    window: *mut c_void,
    send_event: i8,
    time: u32,
    x: f64,
    y: f64,
    axes: *mut f64,
    state: u32,
    button: u32,
    device: *mut c_void,
    x_root: f64,
    y_root: f64,
}

#[repr(C)]
struct GdkEventMotion {
    event_type: c_int,
    window: *mut c_void,
    send_event: i8,
    time: u32,
    x: f64,
    y: f64,
    axes: *mut f64,
    state: u32,
    is_hint: i16,
    device: *mut c_void,
    x_root: f64,
    y_root: f64,
}

// Send a real native mouse press/release into the webview at
// viewport point (x, y). The page receives these as trusted
// input (event.isTrusted === true), unlike el.click() from
// script, which strict players reject for ad Skip buttons.
// Returns true when GTK handled at least the press.
fn fire_trusted_click(wv: *mut c_void, x: f64, y: f64) -> bool {
    unsafe {
        let window = gtk_widget_get_window(wv);
        if window.is_null() {
            return false;
        }
        let scale = gtk_widget_get_scale_factor(wv).max(1) as f64;
        let (x, y) = (x * scale, y * scale);
        let display = gdk_display_get_default();
        let seat = if display.is_null() { std::ptr::null_mut() } else { gdk_display_get_default_seat(display) };
        let device = if seat.is_null() { std::ptr::null_mut() } else { gdk_seat_get_pointer(seat) };
        let (mut ox, mut oy) = (0 as c_int, 0 as c_int);
        gdk_window_get_origin(window, &mut ox, &mut oy);
        gtk_widget_grab_focus(wv);

        let motion = gdk_event_new(GDK_MOTION_NOTIFY);
        if !motion.is_null() {
            let ev = &mut *(motion as *mut GdkEventMotion);
            // gdk_event_free unrefs window and device, so the
            // event must own its own references.
            ev.window = g_object_ref(window);
            ev.send_event = 0;
            ev.time = 0;
            ev.x = x;
            ev.y = y;
            ev.state = 0;
            ev.is_hint = 0;
            ev.device = if device.is_null() { device } else { g_object_ref(device) };
            ev.x_root = ox as f64 + x;
            ev.y_root = oy as f64 + y;
            gtk_widget_event(wv, motion);
            gdk_event_free(motion);
        }

        let mut handled = false;
        for (kind, state) in [(GDK_BUTTON_PRESS, 0u32), (GDK_BUTTON_RELEASE, GDK_BUTTON1_MASK)] {
            let event = gdk_event_new(kind);
            if event.is_null() {
                continue;
            }
            let ev = &mut *(event as *mut GdkEventButton);
            ev.window = g_object_ref(window);
            ev.send_event = 0;
            ev.time = 0;
            ev.x = x;
            ev.y = y;
            ev.state = state;
            ev.button = 1;
            ev.device = if device.is_null() { device } else { g_object_ref(device) };
            ev.x_root = ox as f64 + x;
            ev.y_root = oy as f64 + y;
            if gtk_widget_event(wv, event) != 0 && kind == GDK_BUTTON_PRESS {
                handled = true;
            }
            gdk_event_free(event);
        }
        handled
    }
}

// Fire the click the probe located: trusted native events by
// default, plain DOM click only when asked (--no-trusted) or
// when the native path fails. The reply says which path ran.
fn fire_page_click(ctx: PageClickCtx) {
    let wv = ctx.wv as *mut c_void;
    if ctx.trusted && fire_trusted_click(wv, ctx.x, ctx.y) {
        let _ = ctx.reply.send(r#"{"ok":true,"trusted":true,"via":"gdk-event"}"#.into());
        return;
    }
    eval_js(wv, &agent::click_page_js(ctx.index, false));
    let _ = ctx.reply.send(r#"{"ok":true,"trusted":false,"via":"dom-click"}"#.into());
}

extern "C" fn on_click_js_done(wv: *mut c_void, res: *mut c_void, user_data: *mut c_void) {
    let mut ctx = unsafe { Box::from_raw(user_data as *mut PageClickCtx) };
    let mut err: *mut c_void = std::ptr::null_mut();
    let val = unsafe { webkit_web_view_evaluate_javascript_finish(wv, res, &mut err) };
    if !err.is_null() {
        unsafe {
            g_error_free(err);
            if !val.is_null() { g_object_unref(val); }
        }
        let _ = ctx.reply.send(r#"{"ok":false,"error":"click script error"}"#.into());
        return;
    }
    if val.is_null() {
        let _ = ctx.reply.send(r#"{"ok":false,"error":"unknown ref"}"#.into());
        return;
    }
    let status = js_result_string(val).unwrap_or_default();
    let mut parts = status.split(',');
    let coords = match (parts.next(), parts.next()) {
        (Some(a), Some(b)) => match (a.trim().parse::<f64>(), b.trim().parse::<f64>()) {
            (Ok(x), Ok(y)) => Some((x, y)),
            _ => None,
        },
        _ => None,
    };
    let Some((x, y)) = coords else {
        let _ = ctx.reply.send(r#"{"ok":false,"error":"unknown ref"}"#.into());
        return;
    };
    ctx.x = x;
    ctx.y = y;
    if ctx.cursor {
        // The cursor glide takes about 1.45s; fire the click at
        // arrival so callers observe it already done.
        unsafe {
            g_timeout_add(1600, on_click_reply, Box::into_raw(ctx) as *mut c_void);
        }
    } else {
        fire_page_click(*ctx);
    }
}

extern "C" fn on_click_reply(user_data: *mut c_void) -> c_int {
    let ctx = unsafe { Box::from_raw(user_data as *mut PageClickCtx) };
    fire_page_click(*ctx);
    0
}

// Applies a deferred @e shell click after the agent cursor has
// glided to the control in the shell UI.
extern "C" fn on_shell_click_fire(user_data: *mut c_void) -> c_int {
    let ctx = unsafe { Box::from_raw(user_data as *mut ShellClickCtx) };
    let cell = unsafe { &*(ctx.shell_ptr as *const RefCell<NativeShell>) };
    let mut shell = cell.borrow_mut();
    ensure_agent_visible(&mut shell);
    let (resp, changed) = agent::handle_command(&mut shell.state, &ctx.cmd);
    if changed {
        sync_ui(&mut shell);
    }
    let _ = ctx.reply.send(resp);
    0
}

// Agent page operations only ever target the agent tab. Without
// an agent tab they fail; they never fall back to a user tab.
fn ensure_agent_visible(shell: &mut NativeShell) {
    let Some(agent_id) = shell.state.agent_tab().map(|t| t.id.clone()) else {
        return;
    };
    if shell.state.active_tab_id == agent_id
        && shell.state.split_tab_id.is_none()
        && shell.state.active_surface == ActiveSurface::Web
    {
        return;
    }
    shell.state.active_surface = ActiveSurface::Web;
    // Bring the agent tab to the front alone so the user can
    // actually see the agent cursor glide and click. The user
    // tabs stay in the sidebar, never beside it in a split pane.
    shell.state.split_tab_id = None;
    shell.state.active_tab_id = agent_id;
    sync_ui(shell);
}

fn target_wv(shell: &NativeShell, _force_active: bool) -> Option<(*mut c_void, String)> {
    let active_wv = if shell.state.is_private() { shell.private_wv } else { shell.content_wv };
    let agent_tab = shell.state.agent_tab()?;
    if agent_tab.id != shell.state.active_tab_id {
        return None;
    }
    Some((active_wv, agent_tab.url.clone()))
}

extern "C" fn on_agent_poll(user_data: *mut c_void) -> c_int {
    let cell = unsafe { &*(user_data as *const RefCell<NativeShell>) };
    let mut requests = Vec::new();
    {
        let shell = cell.borrow();
        while let Ok(req) = shell.agent_rx.try_recv() {
            requests.push(req);
        }
    }
    if requests.is_empty() {
        return 1;
    }
    let mut shell = cell.borrow_mut();
    let mut needs_sync = false;
    for req in requests {
        let trimmed = req.cmd.trim().to_string();
        // Page always reads the agent tab, in every form.
        if trimmed == "page" || trimmed == "page agent" || trimmed == "page active" {
            ensure_agent_visible(&mut shell);
            let target = target_wv(&shell, false);
            let Some((target_wv, target_url)) = target else {
                let _ = req.reply.send(r#"{"ok":false,"error":"no web page loaded"}"#.into());
                continue;
            };
            if shell.state.active_surface != ActiveSurface::Web || target_url.is_empty() || target_url == "cariin://newtab" {
                let _ = req.reply.send(r#"{"ok":false,"error":"no web page loaded"}"#.into());
                continue;
            }
            let ctx = Box::new(PageEvalCtx { shell_ptr: user_data, reply: req.reply });
            let cs = cstr(agent::PAGE_COLLECT_JS);
            unsafe {
                webkit_web_view_evaluate_javascript(
                    target_wv,
                    cs.as_ptr(),
                    -1,
                    std::ptr::null(),
                    std::ptr::null(),
                    std::ptr::null_mut(),
                    on_page_js_done as *const c_void,
                    Box::into_raw(ctx) as *mut c_void,
                );
            }
            continue;
        }
        if trimmed == "eval" || trimmed.starts_with("eval ") {
            let script = trimmed[4..].trim().to_string();
            if script.is_empty() {
                let _ = req.reply.send(r#"{"ok":false,"error":"missing script"}"#.into());
                continue;
            }
            ensure_agent_visible(&mut shell);
            let Some((target_wv, target_url)) = target_wv(&shell, false) else {
                let _ = req.reply.send(r#"{"ok":false,"error":"no web page loaded"}"#.into());
                continue;
            };
            if shell.state.active_surface != ActiveSurface::Web || target_url.is_empty() || target_url == "cariin://newtab" {
                let _ = req.reply.send(r#"{"ok":false,"error":"no web page loaded"}"#.into());
                continue;
            }
            let ctx = Box::new(EvalCtx { reply: req.reply, script: script.clone(), retried: false });
            let cs = cstr(&agent::eval_wrap_js(&script));
            unsafe {
                webkit_web_view_evaluate_javascript(
                    target_wv,
                    cs.as_ptr(),
                    -1,
                    std::ptr::null(),
                    std::ptr::null(),
                    std::ptr::null_mut(),
                    on_eval_js_done as *const c_void,
                    Box::into_raw(ctx) as *mut c_void,
                );
            }
            continue;
        }
        if trimmed == "screenshot" || trimmed.starts_with("screenshot ") {
            let path = trimmed[10..].trim().to_string();
            if path.is_empty() {
                let _ = req.reply.send(r#"{"ok":false,"error":"missing path"}"#.into());
                continue;
            }
            ensure_agent_visible(&mut shell);
            let Some((target_wv, target_url)) = target_wv(&shell, false) else {
                let _ = req.reply.send(r#"{"ok":false,"error":"no web page loaded"}"#.into());
                continue;
            };
            if shell.state.active_surface != ActiveSurface::Web || target_url.is_empty() || target_url == "cariin://newtab" {
                let _ = req.reply.send(r#"{"ok":false,"error":"no web page loaded"}"#.into());
                continue;
            }
            let ctx = Box::new(ScreenshotCtx { path, reply: req.reply });
            unsafe {
                webkit_web_view_get_snapshot(
                    target_wv,
                    0,
                    0,
                    std::ptr::null_mut(),
                    on_screenshot_done as *const c_void,
                    Box::into_raw(ctx) as *mut c_void,
                );
            }
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("click ") {
            let (arg_ref, parsed_cursor, trusted) = agent::parse_click_arg(rest.trim());
            // No explicit --cursor/--no-cursor from the CLI:
            // the Settings toggle (agent.cursor) decides.
            let show_cursor = if rest.contains("--cursor") || rest.contains("--no-cursor") {
                parsed_cursor
            } else {
                parsed_cursor
                    || shell.state.settings.get("agent.cursor").map(String::as_str) == Some("true")
            };
            let arg = arg_ref.to_string();
            if let Some(num_str) = arg.strip_prefix("@p") {
                let idx = num_str.parse::<usize>().ok().filter(|&n| n >= 1 && n <= shell.page_refs.len());
                ensure_agent_visible(&mut shell);
                let target = target_wv(&shell, false);
                let Some((target_wv, target_url)) = target else {
                    let _ = req.reply.send(r#"{"ok":false,"error":"unknown ref"}"#.into());
                    continue;
                };
                if idx.is_none() || shell.state.active_surface != ActiveSurface::Web || target_url.is_empty() || target_url == "cariin://newtab" {
                    let _ = req.reply.send(r#"{"ok":false,"error":"unknown ref"}"#.into());
                    continue;
                }
                let ctx = Box::new(PageClickCtx {
                    reply: req.reply,
                    cursor: show_cursor,
                    trusted,
                    wv: target_wv as usize,
                    index: idx.unwrap() - 1,
                    x: 0.0,
                    y: 0.0,
                });
                let js = agent::click_probe_js(idx.unwrap() - 1, show_cursor);
                let cs = cstr(&js);
                unsafe {
                    webkit_web_view_evaluate_javascript(
                        target_wv,
                        cs.as_ptr(),
                        -1,
                        std::ptr::null(),
                        std::ptr::null(),
                        std::ptr::null_mut(),
                        on_click_js_done as *const c_void,
                        Box::into_raw(ctx) as *mut c_void,
                    );
                }
                continue;
            }
            if arg.starts_with("@e") {
                // Show the agent cursor gliding to the shell
                // control first, then apply the click intent.
                let refs = agent::build_refs(&shell.state);
                if let Some(target) = refs.into_iter().find(|r| r.ref_id == arg) {
                    let (shell_wv, label) = match (target.kind.as_str(), target.id.as_str()) {
                        ("tab", _) | ("essential", _) => (
                            shell.sidebar_wv,
                            target.label.strip_prefix("Agent: ").unwrap_or(&target.label).to_string(),
                        ),
                        ("button", "shield") => (shell.topbar_wv, "Shield".to_string()),
                        ("button", "star") => (shell.topbar_wv, "Bookmark".to_string()),
                        ("button", "note") => (shell.topbar_wv, "Notes".to_string()),
                        ("button", "ask") => (shell.topbar_wv, target.label.clone()),
                        ("button", "split") => (shell.topbar_wv, "Split View".to_string()),
                        ("button", "sidebar") => (shell.sidebar_wv, "Toggle Sidebar".to_string()),
                        ("button", "browse") => (shell.sidebar_wv, "Browse".to_string()),
                        ("button", "work") => (shell.sidebar_wv, "Work".to_string()),
                        _ => (shell.sidebar_wv, target.label.clone()),
                    };
                    if show_cursor {
                        eval_js(shell_wv, &agent::shell_cursor_js(&label));
                        let ctx = Box::new(ShellClickCtx {
                            shell_ptr: user_data,
                            cmd: req.cmd.clone(),
                            reply: req.reply,
                        });
                        unsafe {
                            g_timeout_add(1500, on_shell_click_fire, Box::into_raw(ctx) as *mut c_void);
                        }
                    } else {
                        // No cursor: apply the shell click now,
                        // with no glide delay.
                        ensure_agent_visible(&mut shell);
                        let (resp, changed) = agent::handle_command(&mut shell.state, &req.cmd);
                        if changed {
                            needs_sync = true;
                        }
                        let _ = req.reply.send(resp);
                    }
                    continue;
                }
            }
        }
        let (resp, changed) = agent::handle_command(&mut shell.state, &req.cmd);
        if changed {
            needs_sync = true;
        }
        let _ = req.reply.send(resp);
    }
    if needs_sync {
        sync_ui(&mut shell);
    }
    1
}

extern "C" fn on_demo_step_web(user_data: *mut c_void) -> c_int {
    let cell = unsafe { &*(user_data as *const RefCell<NativeShell>) };
    let mut shell = cell.borrow_mut();
    let _ = engine::apply_intent(&mut shell.state, r#"{"type":"navigate","url":"https://example.com"}"#);
    sync_ui(&mut shell);
    0
}

extern "C" fn on_demo_step_work(user_data: *mut c_void) -> c_int {
    let cell = unsafe { &*(user_data as *const RefCell<NativeShell>) };
    let mut shell = cell.borrow_mut();
    let _ = engine::apply_intent(&mut shell.state, r#"{"type":"set_mode","mode":"work"}"#);
    let _ = engine::apply_intent(&mut shell.state, r#"{"type":"work_start","objective":"Compare browser engines"}"#);
    sync_ui(&mut shell);
    0
}

extern "C" fn on_demo_step_settings(user_data: *mut c_void) -> c_int {
    let cell = unsafe { &*(user_data as *const RefCell<NativeShell>) };
    let mut shell = cell.borrow_mut();
    let _ = engine::apply_intent(&mut shell.state, r#"{"type":"set_mode","mode":"browse"}"#);
    let _ = engine::apply_intent(&mut shell.state, r#"{"type":"set_surface","surface":"settings"}"#);
    sync_ui(&mut shell);
    0
}

pub fn run_native(demo_mode: Option<&str>) {
    unsafe {
        gtk_init(std::ptr::null_mut(), std::ptr::null_mut());
        let win = gtk_window_new(0);
        let title = cstr("Cariin");
        gtk_window_set_title(win, title.as_ptr());
        gtk_window_set_default_size(win, 1440, 900);
        let sig_destroy = cstr("destroy");
        g_signal_connect_data(win, sig_destroy.as_ptr(), on_destroy as *const c_void, std::ptr::null_mut(), std::ptr::null(), 0);

        let state = store::load_state();
        let (agent_tx, agent_rx) = mpsc::channel();
        agent::start_socket_server(agent_tx);
        let shell_rc = Rc::new(RefCell::new(NativeShell {
            state,
            sidebar_wv: std::ptr::null_mut(),
            topbar_wv: std::ptr::null_mut(),
            stage_wv: std::ptr::null_mut(),
            toolslot_wv: std::ptr::null_mut(),
            statusbar_wv: std::ptr::null_mut(),
            stack: std::ptr::null_mut(),
            content_wv: std::ptr::null_mut(),
            split_wv: std::ptr::null_mut(),
            private_wv: std::ptr::null_mut(),
            last_nav_seq: 0,
            last_reload_seq: 0,
            last_back_seq: 0,
            last_forward_seq: 0,
            last_clipboard_seq: 0,
            last_loaded_url: String::new(),
            last_split_url: String::new(),
            last_find: String::new(),
            last_private_visible: false,
            last_toolslot_visible: false,
            last_split_visible: false,
            last_sidebar_mode: -1,
            last_stack_web: false,
            last_content_visible: true,
            agent_rx,
            page_refs: Vec::new(),
        }));
        let shared_ptr = Rc::as_ptr(&shell_rc) as *mut c_void;

        let sidebar_wv = make_ui_wv("sidebar", shared_ptr);
        let topbar_wv = make_ui_wv("topbar", shared_ptr);
        let stage_wv = make_ui_wv("stage", shared_ptr);
        let toolslot_wv = make_ui_wv("toolslot", shared_ptr);
        let statusbar_wv = make_ui_wv("statusbar", shared_ptr);

        let content_wv = webkit_web_view_new();
        let split_wv = webkit_web_view_new();
        let eph_ctx = webkit_web_context_new_ephemeral();
        let private_wv = webkit_web_view_new_with_context(eph_ctx);

        // Explicit media settings so agent watch can play video.
        for wv in [content_wv, split_wv, private_wv] {
            let settings = webkit_web_view_get_settings(wv);
            if !settings.is_null() {
                webkit_settings_set_enable_mediasource(settings, 1);
                webkit_settings_set_enable_media_stream(settings, 1);
                webkit_settings_set_media_playback_requires_user_gesture(settings, 0);
            }
        }
        let sig_load = cstr("load-changed");
        let sig_policy = cstr("decide-policy");
        let sig_terminated = cstr("web-process-terminated");
        for wv in [content_wv, private_wv] {
            g_signal_connect_data(wv, sig_load.as_ptr(), on_load_finished as *const c_void, shared_ptr, std::ptr::null(), 0);
            g_signal_connect_data(wv, sig_policy.as_ptr(), on_decide_policy as *const c_void, shared_ptr, std::ptr::null(), 0);
            g_signal_connect_data(wv, sig_terminated.as_ptr(), on_web_process_terminated as *const c_void, shared_ptr, std::ptr::null(), 0);
        }
        g_signal_connect_data(split_wv, sig_load.as_ptr(), on_split_load_finished as *const c_void, shared_ptr, std::ptr::null(), 0);
        g_signal_connect_data(split_wv, sig_policy.as_ptr(), on_decide_policy as *const c_void, shared_ptr, std::ptr::null(), 0);
        g_signal_connect_data(split_wv, sig_terminated.as_ptr(), on_web_process_terminated as *const c_void, shared_ptr, std::ptr::null(), 0);

        let root_box = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 0);
        let right_box = gtk_box_new(GTK_ORIENTATION_VERTICAL, 0);
        let middle_box = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 0);
        let web_box = gtk_box_new(GTK_ORIENTATION_HORIZONTAL, 0);
        let stack = gtk_stack_new();

        gtk_widget_set_size_request(sidebar_wv, 268, -1);
        gtk_widget_set_size_request(topbar_wv, -1, 44);
        gtk_widget_set_size_request(statusbar_wv, -1, 26);
        gtk_widget_set_size_request(toolslot_wv, 340, -1);

        gtk_box_pack_start(web_box, content_wv, 1, 1, 0);
        gtk_box_pack_start(web_box, private_wv, 1, 1, 0);
        gtk_box_pack_start(web_box, split_wv, 1, 1, 0);

        let name_int = cstr("internal");
        let name_web = cstr("web");
        gtk_stack_add_named(stack, stage_wv, name_int.as_ptr());
        gtk_stack_add_named(stack, web_box, name_web.as_ptr());

        gtk_box_pack_start(middle_box, stack, 1, 1, 0);
        gtk_box_pack_start(middle_box, toolslot_wv, 0, 1, 0);

        gtk_box_pack_start(right_box, topbar_wv, 0, 1, 0);
        gtk_box_pack_start(right_box, middle_box, 1, 1, 0);
        gtk_box_pack_start(right_box, statusbar_wv, 0, 1, 0);

        gtk_box_pack_start(root_box, sidebar_wv, 0, 1, 0);
        gtk_box_pack_start(root_box, right_box, 1, 1, 0);

        gtk_container_add(win, root_box);

        {
            let mut s = shell_rc.borrow_mut();
            s.sidebar_wv = sidebar_wv;
            s.topbar_wv = topbar_wv;
            s.stage_wv = stage_wv;
            s.toolslot_wv = toolslot_wv;
            s.statusbar_wv = statusbar_wv;
            s.stack = stack;
            s.content_wv = content_wv;
            s.split_wv = split_wv;
            s.private_wv = private_wv;
        }

        gtk_widget_show_all(win);
        gtk_widget_hide(toolslot_wv);
        gtk_widget_hide(split_wv);
        gtk_widget_hide(private_wv);

        g_timeout_add(600, on_initial_sync, shared_ptr);
        g_timeout_add(50, on_agent_poll, shared_ptr);
        if demo_mode == Some("web") {
            g_timeout_add(1200, on_demo_step_web, shared_ptr);
        } else if demo_mode == Some("work") {
            g_timeout_add(1200, on_demo_step_work, shared_ptr);
        } else if demo_mode == Some("settings") {
            g_timeout_add(1200, on_demo_step_settings, shared_ptr);
        }

        gtk_main();
        std::mem::forget(shell_rc);
    }
}
