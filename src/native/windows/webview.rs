use std::cell::RefCell;
use std::rc::Rc;

use webview2_com::Microsoft::Web::WebView2::Win32::{
    ICoreWebView2, ICoreWebView2Controller, ICoreWebView2Environment,
    COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
};
use webview2_com::{
    take_pwstr, AddScriptToExecuteOnDocumentCreatedCompletedHandler,
    CreateCoreWebView2ControllerCompletedHandler, DocumentTitleChangedEventHandler,
    NavigationCompletedEventHandler, NavigationStartingEventHandler, SourceChangedEventHandler,
    WebMessageReceivedEventHandler, WebResourceRequestedEventHandler,
};
use windows::core::{PCWSTR, PWSTR};
use windows::Win32::Foundation::{BOOL, HGLOBAL, HWND};
use windows::Win32::System::Com::IStream;
use windows::Win32::System::Com::StructuredStorage::CreateStreamOnHGlobal;
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows::Win32::System::WinRT::EventRegistrationToken;

use crate::ui;
use crate::engine;
use crate::net;

use super::shell::{hstring, WebViewSlot, WinShell};
use super::sync::sync_ui;

const UI_BRIDGE_SHIM: &str = r#"(function(){
  if (!window.webkit) window.webkit = {};
  if (!window.webkit.messageHandlers) window.webkit.messageHandlers = {};
  var forwarder = {
    postMessage: function(msg) {
      var host = window['chr' + 'ome'];
      if (host && host.webview) {
        host.webview.postMessage(typeof msg === 'string' ? msg : JSON.stringify(msg));
      }
    }
  };
  window.webkit.messageHandlers.cariin = forwarder;
  window.webkit.messageHandlers.cariin = forwarder;
})();"#;

#[derive(Clone, Copy)]
pub(super) enum UiRole {
    Sidebar,
    Topbar,
    Stage,
    Toolslot,
    Statusbar,
}

impl UiRole {
    fn as_str(self) -> &'static str {
        match self {
            Self::Sidebar => "sidebar",
            Self::Topbar => "topbar",
            Self::Stage => "stage",
            Self::Toolslot => "toolslot",
            Self::Statusbar => "statusbar",
        }
    }

    fn slot_mut(self, shell: &mut WinShell) -> &mut WebViewSlot {
        match self {
            Self::Sidebar => &mut shell.sidebar,
            Self::Topbar => &mut shell.topbar,
            Self::Stage => &mut shell.stage,
            Self::Toolslot => &mut shell.toolslot,
            Self::Statusbar => &mut shell.statusbar,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum ContentKind {
    Primary,
    Private,
    Split,
}

impl ContentKind {
    fn slot_mut(self, shell: &mut WinShell) -> &mut WebViewSlot {
        match self {
            Self::Primary => &mut shell.content,
            Self::Private => &mut shell.private,
            Self::Split => &mut shell.split,
        }
    }
}

fn bytes_to_istream(bytes: &[u8]) -> windows::core::Result<IStream> {
    unsafe {
        let hmem: HGLOBAL = GlobalAlloc(GMEM_MOVEABLE, bytes.len())?;
        let ptr = GlobalLock(hmem) as *mut u8;
        if !ptr.is_null() {
            std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len());
            let _ = GlobalUnlock(hmem);
        }
        CreateStreamOnHGlobal(hmem, BOOL::from(true))
    }
}

fn attach_cariin_scheme(
    env: &ICoreWebView2Environment,
    wv: &ICoreWebView2,
    default_role: &'static str,
) {
    let filter = hstring("cariin://*");
    unsafe {
        let _ = wv.AddWebResourceRequestedFilter(
            PCWSTR(filter.as_ptr()),
            COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
        );
    }
    let env_clone = env.clone();
    let handler = WebResourceRequestedEventHandler::create(Box::new(move |_wv, args| {
        let Some(args) = args else {
            return Ok(());
        };
        let req = unsafe { args.Request()? };
        let mut uri_ptr = PWSTR::null();
        unsafe { req.Uri(&mut uri_ptr)? };
        let uri = take_pwstr(uri_ptr);
        if !uri.starts_with("cariin://") {
            return Ok(());
        }
        let role = if uri.starts_with("cariin://newtab") {
            "stage"
        } else if let Some(rest) = uri.strip_prefix("cariin://ui/") {
            let clean = rest.trim_end_matches('/');
            match clean {
                "sidebar" => "sidebar",
                "topbar" => "topbar",
                "stage" => "stage",
                "toolslot" => "toolslot",
                "statusbar" => "statusbar",
                _ => default_role,
            }
        } else {
            default_role
        };
        let html = ui::html_for_role(role);
        let stream = bytes_to_istream(html.as_bytes())?;
        let status_reason = hstring("OK");
        let headers = hstring("Content-Type: text/html; charset=utf-8");
        let response = unsafe {
            env_clone.CreateWebResourceResponse(
                &stream,
                200,
                PCWSTR(status_reason.as_ptr()),
                PCWSTR(headers.as_ptr()),
            )?
        };
        unsafe { args.SetResponse(&response)? };
        Ok(())
    }));
    let mut token = EventRegistrationToken::default();
    unsafe {
        let _ = wv.add_WebResourceRequested(&handler, &mut token);
    }
}

pub(super) fn create_ui_webview(
    env: &ICoreWebView2Environment,
    hwnd: HWND,
    role: UiRole,
    shell_rc: Rc<RefCell<WinShell>>,
) {
    let env_clone = env.clone();
    let handler = CreateCoreWebView2ControllerCompletedHandler::create(Box::new(
        move |_res, ctrl: Option<ICoreWebView2Controller>| {
            let Some(ctrl) = ctrl else {
                return Ok(());
            };
            let wv = unsafe { ctrl.CoreWebView2()? };
            let shim = hstring(UI_BRIDGE_SHIM);
            let shim_done =
                AddScriptToExecuteOnDocumentCreatedCompletedHandler::create(Box::new(|_, _| Ok(())));
            unsafe {
                let _ = wv.AddScriptToExecuteOnDocumentCreated(PCWSTR(shim.as_ptr()), &shim_done);
            }

            let shell_for_msg = Rc::clone(&shell_rc);
            let msg_handler = WebMessageReceivedEventHandler::create(Box::new(move |_wv, args| {
                let Some(args) = args else {
                    return Ok(());
                };
                let mut msg_ptr = PWSTR::null();
                if unsafe { args.TryGetWebMessageAsString(&mut msg_ptr) }.is_ok() {
                    let msg = take_pwstr(msg_ptr);
                    if !msg.is_empty() {
                        let mut shell = shell_for_msg.borrow_mut();
                        let _ = engine::apply_intent(&mut shell.state, &msg);
                        sync_ui(&mut shell);
                    }
                }
                Ok(())
            }));
            let mut msg_token = EventRegistrationToken::default();
            unsafe {
                let _ = wv.add_WebMessageReceived(&msg_handler, &mut msg_token);
            }

            let html = hstring(&ui::html_for_role(role.as_str()));
            unsafe {
                let _ = wv.NavigateToString(PCWSTR(html.as_ptr()));
            }

            let shell_loaded = Rc::clone(&shell_rc);
            let nav_completed = NavigationCompletedEventHandler::create(Box::new(move |_, _| {
                let mut shell = shell_loaded.borrow_mut();
                sync_ui(&mut shell);
                Ok(())
            }));
            let mut nc_token = EventRegistrationToken::default();
            unsafe {
                let _ = wv.add_NavigationCompleted(&nav_completed, &mut nc_token);
            }

            {
                let mut shell = shell_rc.borrow_mut();
                let slot = role.slot_mut(&mut shell);
                slot.controller = Some(ctrl);
                slot.webview = Some(wv);
                sync_ui(&mut shell);
            }
            Ok(())
        },
    ));
    unsafe {
        let _ = env.CreateCoreWebView2Controller(hwnd, &handler);
    }
}

fn update_tab_from_webview(wv: &ICoreWebView2, shell_rc: &Rc<RefCell<WinShell>>, kind: ContentKind) {
    let mut uri_ptr = PWSTR::null();
    let url = if unsafe { wv.Source(&mut uri_ptr) }.is_ok() {
        take_pwstr(uri_ptr)
    } else {
        String::new()
    };
    let mut title_ptr = PWSTR::null();
    let title = if unsafe { wv.DocumentTitle(&mut title_ptr) }.is_ok() {
        take_pwstr(title_ptr)
    } else {
        String::new()
    };
    let mut can_back = BOOL::default();
    let mut can_forward = BOOL::default();
    unsafe {
        let _ = wv.CanGoBack(&mut can_back);
        let _ = wv.CanGoForward(&mut can_forward);
    }

    let mut shell = shell_rc.borrow_mut();
    // Split view navigations belong to the split (agent) tab,
    // never to the user's active tab.
    let target_id = if matches!(kind, ContentKind::Split) {
        if url.contains("://") && url != "about:blank" {
            shell.last_split_url = url.clone();
        }
        shell.state.split_tab_id.clone().unwrap_or_default()
    } else {
        shell.state.active_tab_id.clone()
    };
    if let Some(tab) = shell.state.tabs.iter_mut().find(|t| t.id == target_id) {
        if !url.is_empty() && url != "about:blank" && tab.url != "cariin://newtab" {
            tab.url = url;
        }
        if !title.is_empty() && tab.url != "cariin://newtab" {
            tab.title = title;
        }
        tab.can_back = can_back.as_bool();
        tab.can_forward = can_forward.as_bool();
    }
    sync_ui(&mut shell);
}

pub(super) fn create_content_webview(
    env: &ICoreWebView2Environment,
    hwnd: HWND,
    kind: ContentKind,
    shell_rc: Rc<RefCell<WinShell>>,
) {
    let env_clone = env.clone();
    let handler = CreateCoreWebView2ControllerCompletedHandler::create(Box::new(
        move |_res, ctrl: Option<ICoreWebView2Controller>| {
            let Some(ctrl) = ctrl else {
                return Ok(());
            };
            let wv = unsafe { ctrl.CoreWebView2()? };

            attach_cariin_scheme(&env_clone, &wv, "stage");

            {
                let shell_nav = Rc::clone(&shell_rc);
                let nav_start =
                    NavigationStartingEventHandler::create(Box::new(move |_wv, args| {
                        let Some(args) = args else {
                            return Ok(());
                        };
                        let mut uri_ptr = PWSTR::null();
                        unsafe { args.Uri(&mut uri_ptr)? };
                        let uri = take_pwstr(uri_ptr);
                        if uri.starts_with("cariin://") {
                            return Ok(());
                        }
                        let domain = net::extract_domain(&uri);
                        let mut shell = shell_nav.borrow_mut();
                        let blocker_on = shell
                            .state
                            .active_profile()
                            .is_some_and(|p| p.blocker_enabled);
                        if net::is_blocked_domain(
                            &domain,
                            blocker_on,
                            &shell.state.paused_blocker_domains,
                        ) || net::is_focus_blocked(
                            &domain,
                            shell.state.focus.active,
                            &shell.state.focus.blocked_domains,
                        ) {
                            shell.state.total_blocked += 1;
                            shell.state.status_notice =
                                format!("Blocked by WebView2 policy: {domain}");
                            unsafe { args.SetCancel(BOOL::from(true))? };
                            sync_ui(&mut shell);
                        }
                        Ok(())
                    }));
                let mut t1 = EventRegistrationToken::default();
                unsafe {
                    let _ = wv.add_NavigationStarting(&nav_start, &mut t1);
                }

                let shell_done = Rc::clone(&shell_rc);
                let nav_done = NavigationCompletedEventHandler::create(Box::new(move |wv, _| {
                    if let Some(wv) = wv {
                        update_tab_from_webview(&wv, &shell_done, kind);
                    }
                    Ok(())
                }));
                let mut t2 = EventRegistrationToken::default();
                unsafe {
                    let _ = wv.add_NavigationCompleted(&nav_done, &mut t2);
                }

                let shell_src = Rc::clone(&shell_rc);
                let src_changed = SourceChangedEventHandler::create(Box::new(move |wv, _| {
                    if let Some(wv) = wv {
                        update_tab_from_webview(&wv, &shell_src, kind);
                    }
                    Ok(())
                }));
                let mut t3 = EventRegistrationToken::default();
                unsafe {
                    let _ = wv.add_SourceChanged(&src_changed, &mut t3);
                }

                let shell_title = Rc::clone(&shell_rc);
                let title_changed =
                    DocumentTitleChangedEventHandler::create(Box::new(move |wv, _| {
                        if let Some(wv) = wv {
                            update_tab_from_webview(&wv, &shell_title, kind);
                        }
                        Ok(())
                    }));
                let mut t4 = EventRegistrationToken::default();
                unsafe {
                    let _ = wv.add_DocumentTitleChanged(&title_changed, &mut t4);
                }
            }

            {
                let mut shell = shell_rc.borrow_mut();
                let slot = kind.slot_mut(&mut shell);
                slot.controller = Some(ctrl);
                slot.webview = Some(wv);
                sync_ui(&mut shell);
            }
            Ok(())
        },
    ));
    unsafe {
        let _ = env.CreateCoreWebView2Controller(hwnd, &handler);
    }
}
