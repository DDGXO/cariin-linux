use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc;

use webview2_com::Microsoft::Web::WebView2::Win32::{
    CreateCoreWebView2EnvironmentWithOptions, ICoreWebView2Environment,
};
use webview2_com::{
    CreateCoreWebView2EnvironmentCompletedHandler, ExecuteScriptCompletedHandler,
};
use windows::core::PCWSTR;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi::UpdateWindow;
use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, LoadCursorW, MessageBoxW,
    PostQuitMessage, RegisterClassW, SetTimer, ShowWindow, TranslateMessage, CS_HREDRAW,
    CS_VREDRAW, CW_USEDEFAULT, HMENU, IDC_ARROW, MB_ICONERROR, MB_OK, MSG, SW_SHOW,
    WINDOW_EX_STYLE, WM_DESTROY, WM_SIZE, WM_TIMER, WNDCLASSW, WS_OVERLAPPEDWINDOW, WS_VISIBLE,
};

pub(super) fn show_error(text: &str) {
    if std::env::args().any(|a| a == "--selftest") {
        super::selftest::log_line(&format!("ERROR {text}"));
        return;
    }
    let body = hstring(text);
    let caption = hstring("Cariin");
    unsafe {
        let _ = MessageBoxW(None, PCWSTR(body.as_ptr()), PCWSTR(caption.as_ptr()), MB_OK | MB_ICONERROR);
    }
}

use crate::agent;
use crate::engine;
use crate::json;
use crate::model::ActiveSurface;
use crate::store;

use super::shell::{hstring, WinShell};
use super::sync::{layout_webviews, sync_ui};
use super::webview::{create_ui_webview, create_content_webview, UiRole, ContentKind};

const TIMER_INITIAL_SYNC: usize = 1;
const TIMER_AGENT_POLL: usize = 2;
const TIMER_DEMO_STEP: usize = 3;
const TIMER_SELFTEST: usize = 90;

thread_local! {
    pub(super) static SHELL_TLS: RefCell<Option<Rc<RefCell<WinShell>>>> = const { RefCell::new(None) };
    static DEMO_TLS: RefCell<Option<String>> = const { RefCell::new(None) };
}

fn agent_target(shell: &WinShell, force_active: bool) -> (Option<webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2>, String) {
    let active_wv = if shell.state.is_private() {
        shell.private.webview.clone()
    } else {
        shell.content.webview.clone()
    };
    if !force_active {
        if let Some(agent_tab) = shell.state.agent_tab() {
            if agent_tab.id == shell.state.active_tab_id {
                return (active_wv, agent_tab.url.clone());
            }
            if !shell.state.is_private()
                && shell.state.split_tab_id.as_deref() == Some(agent_tab.id.as_str())
            {
                return (shell.split.webview.clone(), agent_tab.url.clone());
            }
            return (None, String::new());
        }
    }
    let url = shell.state.active_tab().map(|t| t.url.clone()).unwrap_or_default();
    (active_wv, url)
}

fn ensure_agent_visible(shell: &mut WinShell) {
    let Some(agent_id) = shell.state.agent_tab().map(|t| t.id.clone()) else {
        return;
    };
    if shell.state.is_private() || shell.state.active_tab_id == agent_id {
        return;
    }
    if shell.state.split_tab_id.as_deref() != Some(agent_id.as_str()) {
        shell.state.split_tab_id = Some(agent_id);
        sync_ui(shell);
    }
}

fn handle_agent_poll(shell_rc: &Rc<RefCell<WinShell>>) {
    let mut requests = Vec::new();
    {
        let shell = shell_rc.borrow();
        while let Ok(req) = shell.agent_rx.try_recv() {
            requests.push(req);
        }
    }
    if requests.is_empty() {
        return;
    }

    let mut shell = shell_rc.borrow_mut();
    let mut needs_sync = false;
    for req in requests {
        let trimmed = req.cmd.trim();
        if trimmed == "page" || trimmed == "page agent" || trimmed == "page active" {
            let force_active = trimmed == "page active";
            if !force_active {
                ensure_agent_visible(&mut shell);
            }
            let (active_wv, target_url) = agent_target(&shell, force_active);
            if shell.state.active_surface != ActiveSurface::Web
                || target_url.is_empty()
                || target_url == "cariin://newtab"
            {
                let _ = req
                    .reply
                    .send(r#"{"ok":false,"error":"no web page loaded"}"#.into());
                continue;
            }
            let Some(wv) = active_wv else {
                let _ = req
                    .reply
                    .send(r#"{"ok":false,"error":"webview not ready"}"#.into());
                continue;
            };
            let reply = req.reply;
            let shell_clone = Rc::clone(shell_rc);
            let cb = ExecuteScriptCompletedHandler::create(Box::new(move |err, raw_json| {
                if err.is_err() {
                    let _ = reply.send(r#"{"ok":false,"error":"page script error"}"#.into());
                    return Ok(());
                }
                let raw = raw_json.to_string();
                let unwrapped = json::parse(&raw)
                    .and_then(|v| v.as_str().map(str::to_string))
                    .unwrap_or(raw);
                match agent::parse_page_items(&unwrapped) {
                    Ok(items) => {
                        let resp = agent::format_page_response(&items);
                        shell_clone.borrow_mut().page_refs = items;
                        let _ = reply.send(resp);
                    }
                    Err(e) => {
                        let _ = reply.send(format!(r#"{{"ok":false,"error":{}}}"#, json::escape(&e)));
                    }
                }
                Ok(())
            }));
            let script = hstring(agent::PAGE_COLLECT_JS);
            unsafe {
                let _ = wv.ExecuteScript(PCWSTR(script.as_ptr()), &cb);
            }
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("click ") {
            let (arg, show_cursor, _trusted) = agent::parse_click_arg(rest.trim());
            if let Some(num_str) = arg.strip_prefix("@p") {
                let idx = num_str
                    .parse::<usize>()
                    .ok()
                    .filter(|&n| n >= 1 && n <= shell.page_refs.len());
                ensure_agent_visible(&mut shell);
                let (active_wv, target_url) = agent_target(&shell, false);
                if idx.is_none()
                    || shell.state.active_surface != ActiveSurface::Web
                    || target_url.is_empty()
                    || target_url == "cariin://newtab"
                {
                    let _ = req.reply.send(r#"{"ok":false,"error":"unknown ref"}"#.into());
                    continue;
                }
                let Some(wv) = active_wv else {
                    let _ = req
                        .reply
                        .send(r#"{"ok":false,"error":"webview not ready"}"#.into());
                    continue;
                };
                let reply = req.reply;
                let cb = ExecuteScriptCompletedHandler::create(Box::new(move |err, raw| {
                    if err.is_err() {
                        let _ = reply.send(r#"{"ok":false,"error":"click script error"}"#.into());
                        return Ok(());
                    }
                    let s = raw.to_string();
                    if s == "\"ok\"" || s == "ok" {
                        let _ = reply.send(r#"{"ok":true}"#.into());
                    } else {
                        let _ = reply.send(r#"{"ok":false,"error":"unknown ref"}"#.into());
                    }
                    Ok(())
                }));
                let js = agent::click_page_js(idx.unwrap() - 1, show_cursor);
                let script = hstring(&js);
                unsafe {
                    let _ = wv.ExecuteScript(PCWSTR(script.as_ptr()), &cb);
                }
                continue;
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
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_SIZE => {
            SHELL_TLS.with(|cell| {
                if let Some(shell_rc) = cell.borrow().as_ref() {
                    let shell = shell_rc.borrow();
                    layout_webviews(&shell);
                }
            });
            LRESULT(0)
        }
        WM_TIMER => {
            match wparam.0 {
                TIMER_INITIAL_SYNC => {
                    let _ = windows::Win32::UI::WindowsAndMessaging::KillTimer(
                        hwnd,
                        TIMER_INITIAL_SYNC,
                    );
                    SHELL_TLS.with(|cell| {
                        if let Some(shell_rc) = cell.borrow().as_ref() {
                            let mut shell = shell_rc.borrow_mut();
                            sync_ui(&mut shell);
                        }
                    });
                }
                TIMER_AGENT_POLL => {
                    SHELL_TLS.with(|cell| {
                        if let Some(shell_rc) = cell.borrow().as_ref() {
                            handle_agent_poll(shell_rc);
                        }
                    });
                }
                TIMER_SELFTEST => {
                    super::selftest::tick();
                }
                TIMER_DEMO_STEP => {
                    let _ = windows::Win32::UI::WindowsAndMessaging::KillTimer(
                        hwnd,
                        TIMER_DEMO_STEP,
                    );
                    let mode = DEMO_TLS.with(|d| d.borrow().clone());
                    SHELL_TLS.with(|cell| {
                        if let Some(shell_rc) = cell.borrow().as_ref() {
                            let mut shell = shell_rc.borrow_mut();
                            match mode.as_deref() {
                                Some("web") => {
                                    let _ = engine::apply_intent(
                                        &mut shell.state,
                                        r#"{"type":"navigate","url":"https://example.com"}"#,
                                    );
                                }
                                Some("work") => {
                                    let _ = engine::apply_intent(
                                        &mut shell.state,
                                        r#"{"type":"set_mode","mode":"work"}"#,
                                    );
                                    let _ = engine::apply_intent(
                                        &mut shell.state,
                                        r#"{"type":"work_start","objective":"Compare browser engines"}"#,
                                    );
                                }
                                Some("settings") => {
                                    let _ = engine::apply_intent(
                                        &mut shell.state,
                                        r#"{"type":"set_mode","mode":"browse"}"#,
                                    );
                                    let _ = engine::apply_intent(
                                        &mut shell.state,
                                        r#"{"type":"set_surface","surface":"settings"}"#,
                                    );
                                }
                                _ => {}
                            }
                            sync_ui(&mut shell);
                        }
                    });
                }
                _ => {}
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

pub fn run_native(demo_mode: Option<&str>) {
    let selftest_mode = std::env::args().any(|a| a == "--selftest");
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);

        let hinstance = GetModuleHandleW(None).unwrap_or_default();
        let class_name = hstring("CariinWindowClass");
        let title = hstring("Cariin");

        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(wnd_proc),
            hInstance: hinstance.into(),
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            lpszClassName: PCWSTR(class_name.as_ptr()),
            ..Default::default()
        };
        RegisterClassW(&wc);

        let hwnd = CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            PCWSTR(class_name.as_ptr()),
            PCWSTR(title.as_ptr()),
            if selftest_mode { WS_OVERLAPPEDWINDOW } else { WS_OVERLAPPEDWINDOW | WS_VISIBLE },
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            1440,
            900,
            None,
            HMENU::default(),
            hinstance,
            None,
        )
        .expect("CreateWindowExW failed");

        if !selftest_mode {
            let _ = ShowWindow(hwnd, SW_SHOW);
        }
        let _ = UpdateWindow(hwnd);

        let state = store::load_state();
        let (agent_tx, agent_rx) = mpsc::channel();
        agent::start_socket_server(agent_tx);

        let shell_rc = Rc::new(RefCell::new(WinShell::new(state, hwnd, agent_rx)));
        SHELL_TLS.with(|cell| {
            *cell.borrow_mut() = Some(Rc::clone(&shell_rc));
        });
        if let Some(m) = demo_mode {
            DEMO_TLS.with(|d| {
                *d.borrow_mut() = Some(m.to_string());
            });
        }

        let shell_for_env = Rc::clone(&shell_rc);
        let env_handler = CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(
            move |res, env: Option<ICoreWebView2Environment>| {
                let Some(env) = env else {
                    let code = match &res { Err(e) => format!("{:#010x}", e.code().0 as u32), Ok(()) => "unknown".into() };
                    show_error(&format!("WebView2 environment gagal dibuat (HRESULT {code}). Pastikan WebView2 Runtime terpasang."));
                    return Ok(());
                };
                shell_for_env.borrow_mut().env = Some(env.clone());

                create_ui_webview(&env, hwnd, UiRole::Sidebar, Rc::clone(&shell_for_env));
                create_ui_webview(&env, hwnd, UiRole::Topbar, Rc::clone(&shell_for_env));
                create_ui_webview(&env, hwnd, UiRole::Stage, Rc::clone(&shell_for_env));
                create_ui_webview(&env, hwnd, UiRole::Toolslot, Rc::clone(&shell_for_env));
                create_ui_webview(&env, hwnd, UiRole::Statusbar, Rc::clone(&shell_for_env));

                create_content_webview(&env, hwnd, ContentKind::Primary, Rc::clone(&shell_for_env));
                create_content_webview(&env, hwnd, ContentKind::Private, Rc::clone(&shell_for_env));
                create_content_webview(&env, hwnd, ContentKind::Split, Rc::clone(&shell_for_env));
                Ok(())
            },
        ));
        let udf_base = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".into());
        let udf = format!("{udf_base}\\Cariin\\WebView2Data");
        let _ = std::fs::create_dir_all(&udf);
        let udf_hs = hstring(&udf);
        let _ = CreateCoreWebView2EnvironmentWithOptions(
            PCWSTR::null(),
            PCWSTR(udf_hs.as_ptr()),
            None,
            &env_handler,
        );

        SetTimer(hwnd, TIMER_INITIAL_SYNC, 600, None);
        if selftest_mode {
            SetTimer(hwnd, TIMER_SELFTEST, 400, None);
        }
        SetTimer(hwnd, TIMER_AGENT_POLL, 50, None);
        if demo_mode.is_some() {
            SetTimer(hwnd, TIMER_DEMO_STEP, 1200, None);
        }

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, HWND::default(), 0, 0).into() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
