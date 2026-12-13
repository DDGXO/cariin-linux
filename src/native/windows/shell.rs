use std::sync::mpsc::Receiver;

use webview2_com::Microsoft::Web::WebView2::Win32::{
    ICoreWebView2, ICoreWebView2Controller, ICoreWebView2Environment,
};
use windows::core::{HSTRING, PCWSTR};
use windows::Win32::Foundation::HWND;

use crate::agent::{AgentRequest, PageItem};
use crate::model::AppState;

#[derive(Default)]
pub(super) struct WebViewSlot {
    pub(super) controller: Option<ICoreWebView2Controller>,
    pub(super) webview: Option<ICoreWebView2>,
}

pub(super) struct WinShell {
    pub(super) state: AppState,
    pub(super) hwnd: HWND,
    pub(super) env: Option<ICoreWebView2Environment>,
    pub(super) sidebar: WebViewSlot,
    pub(super) topbar: WebViewSlot,
    pub(super) stage: WebViewSlot,
    pub(super) toolslot: WebViewSlot,
    pub(super) statusbar: WebViewSlot,
    pub(super) content: WebViewSlot,
    pub(super) private: WebViewSlot,
    pub(super) split: WebViewSlot,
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

impl WinShell {
    pub(super) fn new(state: AppState, hwnd: HWND, agent_rx: Receiver<AgentRequest>) -> Self {
        Self {
            state,
            hwnd,
            env: None,
            sidebar: WebViewSlot::default(),
            topbar: WebViewSlot::default(),
            stage: WebViewSlot::default(),
            toolslot: WebViewSlot::default(),
            statusbar: WebViewSlot::default(),
            content: WebViewSlot::default(),
            private: WebViewSlot::default(),
            split: WebViewSlot::default(),
            last_nav_seq: 0,
            last_reload_seq: 0,
            last_back_seq: 0,
            last_forward_seq: 0,
            last_clipboard_seq: 0,
            last_loaded_url: String::new(),
            last_split_url: String::new(),
            last_find: String::new(),
            agent_rx,
            page_refs: Vec::new(),
        }
    }
}

pub(super) fn hstring(s: &str) -> HSTRING {
    HSTRING::from(s)
}

pub(super) fn eval_js(slot: &WebViewSlot, script: &str) {
    if let Some(wv) = &slot.webview {
        let hs = hstring(script);
        unsafe {
            let _ = wv.ExecuteScript(PCWSTR(hs.as_ptr()), None);
        }
    }
}
