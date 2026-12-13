use std::cell::RefCell;
use std::fs::OpenOptions;
use std::io::Write;

use webview2_com::ExecuteScriptCompletedHandler;
use windows::core::PCWSTR;
use windows::Win32::UI::WindowsAndMessaging::PostQuitMessage;

use super::run::SHELL_TLS;
use super::shell::{hstring, WebViewSlot};

pub(super) fn log_line(text: &str) {
    let base = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".into());
    let dir = format!("{base}\\Cariin");
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(format!("{dir}\\selftest.log")) {
        let _ = writeln!(f, "{text}");
    }
}

struct Step {
    name: &'static str,
    source: &'static str,
    fire: &'static str,
    verify_slot: &'static str,
    verify: &'static str,
    expect: &'static str,
    wait_ticks: u32,
}

fn steps() -> Vec<Step> {
    vec![
        Step { name: "ask_open", source: "topbar", fire: "intent({type:'set_tool_slot',slot:'ask'})", verify_slot: "toolslot", verify: "(S.tool_slot==='ask' && document.getElementById('root').innerText.length>0)", expect: "true", wait_ticks: 3 },
        Step { name: "ask_dom", source: "toolslot", fire: "", verify_slot: "toolslot", verify: "document.getElementById('root').innerText.includes('Ask')", expect: "true", wait_ticks: 1 },
        Step { name: "work_mode", source: "sidebar", fire: "intent({type:'set_mode',mode:'work'})", verify_slot: "stage", verify: "(S.mode==='work' && S.active_surface==='work')", expect: "true", wait_ticks: 3 },
        Step { name: "browse_back", source: "sidebar", fire: "intent({type:'set_mode',mode:'browse'})", verify_slot: "sidebar", verify: "S.mode", expect: "\"browse\"", wait_ticks: 3 },
        Step { name: "focus_on", source: "stage", fire: "intent({type:'focus_toggle'})", verify_slot: "statusbar", verify: "S.focus.active", expect: "true", wait_ticks: 3 },
        Step { name: "navigate", source: "topbar", fire: "intent({type:'navigate',url:'https://example.com'})", verify_slot: "topbar", verify: "(S.tabs.find(t=>t.id===S.active_tab_id)||{}).url||''", expect: "example.com", wait_ticks: 8 },
        Step { name: "star_bookmark", source: "topbar", fire: "intent({type:'bookmark_toggle'})", verify_slot: "topbar", verify: "S.bookmarks.length", expect: "1", wait_ticks: 3 },
        Step { name: "tab_new", source: "sidebar", fire: "intent({type:'tab_new'})", verify_slot: "sidebar", verify: "S.tabs.length", expect: "2", wait_ticks: 3 },
        Step { name: "split_view", source: "sidebar", fire: "var o=S.tabs.find(t=>t.id!==S.active_tab_id); intent({type:'split_toggle',id:o?o.id:''})", verify_slot: "stage", verify: "(S.split_tab_id!==null && S.split_tab_id!==undefined)", expect: "true", wait_ticks: 3 },
        Step { name: "theme_dark", source: "stage", fire: "intent({type:'setting_set',key:'ui.theme',value:'dark'})", verify_slot: "stage", verify: "document.documentElement.getAttribute('data-theme')", expect: "\"dark\"", wait_ticks: 3 },
        Step { name: "surface_history", source: "sidebar", fire: "intent({type:'set_surface',surface:'history'})", verify_slot: "stage", verify: "S.active_surface", expect: "\"history\"", wait_ticks: 3 },
        Step { name: "launcher_open", source: "sidebar", fire: "intent({type:'launcher_toggle'})", verify_slot: "sidebar", verify: "S.launcher_open", expect: "true", wait_ticks: 3 },
    ]
}

struct TState {
    ticks: u32,
    step: usize,
    phase: u8,
    wait_left: u32,
    passed: u32,
    failed: u32,
}

thread_local! {
    static TS: RefCell<TState> = const { RefCell::new(TState { ticks: 0, step: 0, phase: 0, wait_left: 0, passed: 0, failed: 0 }) };
}

fn slot_by_name<'a>(shell: &'a super::shell::WinShell, name: &str) -> &'a WebViewSlot {
    match name {
        "sidebar" => &shell.sidebar,
        "topbar" => &shell.topbar,
        "stage" => &shell.stage,
        "toolslot" => &shell.toolslot,
        "statusbar" => &shell.statusbar,
        _ => &shell.stage,
    }
}

fn eval(slot: &WebViewSlot, script: &str) {
    if let Some(wv) = &slot.webview {
        let hs = hstring(script);
        unsafe {
            let _ = wv.ExecuteScript(PCWSTR(hs.as_ptr()), None);
        }
    }
}

pub(super) fn tick() {
    let all = steps();
    let (step_idx, phase, wait_left, ticks) = TS.with(|t| {
        let t = t.borrow();
        (t.step, t.phase, t.wait_left, t.ticks)
    });
    TS.with(|t| t.borrow_mut().ticks += 1);

    let shell_rc = SHELL_TLS.with(|cell| cell.borrow().clone());
    let Some(shell_rc) = shell_rc else { return };

    if step_idx >= all.len() {
        let (p, f) = TS.with(|t| { let t = t.borrow(); (t.passed, t.failed) });
        log_line(&format!("SELFTEST DONE pass={p} fail={f}"));
        unsafe { PostQuitMessage(0) };
        return;
    }

    let ready = {
        let shell = shell_rc.borrow();
        shell.sidebar.webview.is_some()
            && shell.topbar.webview.is_some()
            && shell.stage.webview.is_some()
            && shell.toolslot.webview.is_some()
            && shell.statusbar.webview.is_some()
    };
    if !ready {
        if ticks > 75 {
            log_line("SELFTEST TIMEOUT webviews not ready");
            unsafe { PostQuitMessage(0) };
        }
        return;
    }
    if ticks < 4 {
        return;
    }

    let step = &all[step_idx];
    match phase {
        0 => {
            let shell = shell_rc.borrow();
            if !step.fire.is_empty() {
                eval(slot_by_name(&shell, step.source), step.fire);
            }
            TS.with(|t| {
                let mut t = t.borrow_mut();
                t.phase = 1;
                t.wait_left = step.wait_ticks;
            });
        }
        1 => {
            if wait_left > 0 {
                TS.with(|t| t.borrow_mut().wait_left -= 1);
                return;
            }
            let wv = {
                let shell = shell_rc.borrow();
                slot_by_name(&shell, step.verify_slot).webview.clone()
            };
            let Some(wv) = wv else {
                log_line(&format!("STEP {} FAIL verify webview missing", step.name));
                TS.with(|t| {
                    let mut t = t.borrow_mut();
                    t.failed += 1;
                    t.step += 1;
                    t.phase = 0;
                });
                return;
            };
            let name = step.name;
            let expect = step.expect;
            let handler = ExecuteScriptCompletedHandler::create(Box::new(move |err, raw| {
                let got = raw.to_string();
                let ok = !err.is_err() && got.trim().contains(expect);
                if ok {
                    log_line(&format!("STEP {name} PASS got={}", got.trim()));
                } else {
                    log_line(&format!("STEP {name} FAIL got={} expect_contains={expect}", got.trim()));
                }
                TS.with(|t| {
                    let mut t = t.borrow_mut();
                    if ok { t.passed += 1 } else { t.failed += 1 }
                    t.step += 1;
                    t.phase = 0;
                });
                Ok(())
            }));
            let hs = hstring(step.verify);
            unsafe {
                let _ = wv.ExecuteScript(PCWSTR(hs.as_ptr()), &handler);
            }
            TS.with(|t| t.borrow_mut().phase = 2);
        }
        _ => {}
    }
}
