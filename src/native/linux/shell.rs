use std::ffi::{c_void, CString};
use std::sync::mpsc::Receiver;

use crate::agent::{AgentRequest, PageItem};
use crate::ui;
use crate::model::AppState;

use super::ffi::{
    g_signal_connect_data, webkit_user_content_manager_register_script_message_handler,
    webkit_web_view_evaluate_javascript, webkit_web_view_get_user_content_manager,
    webkit_web_view_load_html, webkit_web_view_new,
};
use super::run::on_ipc;

pub(super) struct NativeShell {
    pub(super) state: AppState,
    pub(super) sidebar_wv: *mut c_void,
    pub(super) topbar_wv: *mut c_void,
    pub(super) stage_wv: *mut c_void,
    pub(super) toolslot_wv: *mut c_void,
    pub(super) statusbar_wv: *mut c_void,
    pub(super) stack: *mut c_void,
    pub(super) content_wv: *mut c_void,
    pub(super) split_wv: *mut c_void,
    pub(super) private_wv: *mut c_void,
    pub(super) last_nav_seq: u64,
    pub(super) last_reload_seq: u64,
    pub(super) last_back_seq: u64,
    pub(super) last_forward_seq: u64,
    pub(super) last_clipboard_seq: u64,
    pub(super) last_loaded_url: String,
    pub(super) last_split_url: String,
    pub(super) last_find: String,
    pub(super) agent_rx: Receiver<AgentRequest>,
    pub(super) page_refs: Vec<PageItem>,
}

pub(super) fn cstr(s: &str) -> CString {
    CString::new(s).unwrap_or_else(|_| CString::new("").unwrap())
}

pub(super) fn eval_js(wv: *mut c_void, script: &str) {
    let cs = cstr(script);
    unsafe {
        webkit_web_view_evaluate_javascript(
            wv,
            cs.as_ptr(),
            -1,
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null_mut(),
            std::ptr::null(),
            std::ptr::null_mut(),
        );
    }
}

pub(super) fn make_ui_wv(role: &str, shared_ptr: *mut c_void) -> *mut c_void {
    unsafe {
        let wv = webkit_web_view_new();
        let ucm = webkit_web_view_get_user_content_manager(wv);
        let handler = cstr("cariin");
        webkit_user_content_manager_register_script_message_handler(ucm, handler.as_ptr());
        let handler_alias = cstr("cariin");
        webkit_user_content_manager_register_script_message_handler(ucm, handler_alias.as_ptr());
        let sig = cstr("script-message-received::cariin");
        g_signal_connect_data(ucm, sig.as_ptr(), on_ipc as *const c_void, shared_ptr, std::ptr::null(), 0);
        let sig_alias = cstr("script-message-received::cariin");
        g_signal_connect_data(ucm, sig_alias.as_ptr(), on_ipc as *const c_void, shared_ptr, std::ptr::null(), 0);
        let html = ui::html_for_role(role);
        let ch = cstr(&html);
        let base = cstr("cariin://ui/");
        webkit_web_view_load_html(wv, ch.as_ptr(), base.as_ptr());
        wv
    }
}
