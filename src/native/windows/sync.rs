use windows::core::PCWSTR;
use windows::Win32::Foundation::{BOOL, HWND, RECT};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
};
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
use windows::Win32::UI::WindowsAndMessaging::GetClientRect;

use crate::engine;
use crate::json;
use crate::model::{ActiveSurface, SidebarMode, ToolSlot};

use super::shell::{eval_js, hstring, WebViewSlot, WinShell};

const CF_UNICODETEXT_ID: u32 = 13;

fn set_slot_rect(slot: &WebViewSlot, rect: RECT, visible: bool) {
    if let Some(ctrl) = &slot.controller {
        unsafe {
            let _ = ctrl.SetIsVisible(BOOL::from(visible));
            if visible {
                let _ = ctrl.SetBounds(rect);
            }
        }
    }
}

pub(super) fn layout_webviews(shell: &WinShell) {
    let mut client = RECT::default();
    unsafe {
        if GetClientRect(shell.hwnd, &mut client).is_err() {
            return;
        }
    }
    let total_w = (client.right - client.left).max(1);
    let total_h = (client.bottom - client.top).max(1);

    let sidebar_w = match shell.state.sidebar_mode {
        SidebarMode::Hidden => 0,
        SidebarMode::Compact => 64,
        SidebarMode::Expanded => (shell.state.sidebar_width as i32).clamp(160, total_w / 2),
    };
    let topbar_h = 44;
    let statusbar_h = 26;
    let toolslot_w = if shell.state.tool_slot == ToolSlot::None {
        0
    } else {
        340.min((total_w - sidebar_w) / 2).max(0)
    };

    let right_x = sidebar_w;
    let mid_top = topbar_h;
    let mid_bottom = (total_h - statusbar_h).max(mid_top);
    let mid_right = (total_w - toolslot_w).max(right_x);

    set_slot_rect(
        &shell.sidebar,
        RECT {
            left: 0,
            top: 0,
            right: sidebar_w,
            bottom: total_h,
        },
        sidebar_w > 0,
    );
    set_slot_rect(
        &shell.topbar,
        RECT {
            left: right_x,
            top: 0,
            right: total_w,
            bottom: topbar_h,
        },
        true,
    );
    set_slot_rect(
        &shell.statusbar,
        RECT {
            left: right_x,
            top: mid_bottom,
            right: total_w,
            bottom: total_h,
        },
        true,
    );
    set_slot_rect(
        &shell.toolslot,
        RECT {
            left: mid_right,
            top: mid_top,
            right: total_w,
            bottom: mid_bottom,
        },
        toolslot_w > 0,
    );

    let active_url = shell
        .state
        .active_tab()
        .map(|t| t.url.as_str())
        .unwrap_or("cariin://newtab");
    let split_real = shell
        .state
        .split_tab_id
        .as_ref()
        .and_then(|id| shell.state.tabs.iter().find(|t| &t.id == id))
        .is_some_and(|t| t.url != "cariin://newtab");
    let active_real = active_url != "cariin://newtab";
    let is_real_web =
        shell.state.active_surface == ActiveSurface::Web && (active_real || split_real);

    let stage_rect = RECT {
        left: right_x,
        top: mid_top,
        right: mid_right,
        bottom: mid_bottom,
    };
    set_slot_rect(&shell.stage, stage_rect, !is_real_web);

    let has_split = is_real_web && split_real;

    let primary_right = if has_split && active_real {
        right_x + (mid_right - right_x) / 2
    } else {
        mid_right
    };
    let primary_rect = RECT {
        left: right_x,
        top: mid_top,
        right: primary_right,
        bottom: mid_bottom,
    };
    let is_private = shell.state.is_private();
    set_slot_rect(&shell.content, primary_rect, is_real_web && active_real && !is_private);
    set_slot_rect(&shell.private, primary_rect, is_real_web && active_real && is_private);

    let split_rect = RECT {
        left: primary_right,
        top: mid_top,
        right: mid_right,
        bottom: mid_bottom,
    };
    set_slot_rect(&shell.split, split_rect, has_split);
}

fn copy_to_clipboard(hwnd: HWND, text: &str) {
    let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
    let byte_len = wide.len() * std::mem::size_of::<u16>();
    unsafe {
        if OpenClipboard(hwnd).is_err() {
            return;
        }
        let _ = EmptyClipboard();
        if let Ok(hmem) = GlobalAlloc(GMEM_MOVEABLE, byte_len) {
            let ptr = GlobalLock(hmem) as *mut u16;
            if !ptr.is_null() {
                std::ptr::copy_nonoverlapping(wide.as_ptr(), ptr, wide.len());
                let _ = GlobalUnlock(hmem);
                let _ = SetClipboardData(CF_UNICODETEXT_ID, windows::Win32::Foundation::HANDLE(hmem.0));
            }
        }
        let _ = CloseClipboard();
    }
}

pub(super) fn sync_ui(shell: &mut WinShell) {
    let json_state = engine::project_state_json(&shell.state);
    let script = format!("if (window.__cariinUpdate) window.__cariinUpdate({json_state});");
    eval_js(&shell.sidebar, &script);
    eval_js(&shell.topbar, &script);
    eval_js(&shell.stage, &script);
    eval_js(&shell.toolslot, &script);
    eval_js(&shell.statusbar, &script);

    layout_webviews(shell);

    let active_url = shell
        .state
        .active_tab()
        .map(|t| t.url.clone())
        .unwrap_or_else(|| "cariin://newtab".into());
    let is_real_web =
        shell.state.active_surface == ActiveSurface::Web && active_url != "cariin://newtab";
    let is_private = shell.state.is_private();

    let active_slot = if is_private {
        &shell.private
    } else {
        &shell.content
    };

    if is_real_web && (shell.state.nav_seq != shell.last_nav_seq || active_url != shell.last_loaded_url)
    {
        shell.last_nav_seq = shell.state.nav_seq;
        shell.last_loaded_url = active_url.clone();
        if let Some(wv) = &active_slot.webview {
            let hu = hstring(&active_url);
            unsafe {
                let _ = wv.Navigate(PCWSTR(hu.as_ptr()));
            }
        }
    } else if !is_real_web {
        shell.last_nav_seq = shell.state.nav_seq;
    }

    if shell.state.reload_seq != shell.last_reload_seq {
        shell.last_reload_seq = shell.state.reload_seq;
        if let Some(wv) = &active_slot.webview {
            unsafe {
                let _ = wv.Reload();
            }
        }
    }
    if shell.state.back_seq != shell.last_back_seq {
        shell.last_back_seq = shell.state.back_seq;
        if let Some(wv) = &active_slot.webview {
            unsafe {
                let _ = wv.GoBack();
            }
        }
    }
    if shell.state.forward_seq != shell.last_forward_seq {
        shell.last_forward_seq = shell.state.forward_seq;
        if let Some(wv) = &active_slot.webview {
            unsafe {
                let _ = wv.GoForward();
            }
        }
    }

    if shell.state.clipboard_seq != shell.last_clipboard_seq {
        shell.last_clipboard_seq = shell.state.clipboard_seq;
        copy_to_clipboard(shell.hwnd, &shell.state.clipboard_text);
    }

    if let Some(split_id) = &shell.state.split_tab_id {
        if let Some(st) = shell.state.tabs.iter().find(|t| &t.id == split_id) {
            if st.url != "cariin://newtab" && st.url != shell.last_split_url {
                shell.last_split_url = st.url.clone();
                if let Some(wv) = &shell.split.webview {
                    let hu = hstring(&st.url);
                    unsafe {
                        let _ = wv.Navigate(PCWSTR(hu.as_ptr()));
                    }
                }
            }
        }
    }

    if shell.state.find_query != shell.last_find {
        shell.last_find = shell.state.find_query.clone();
        if !shell.last_find.is_empty() {
            let find_js = format!("window.find({});", json::escape(&shell.last_find));
            eval_js(active_slot, &find_js);
        }
    }
}
