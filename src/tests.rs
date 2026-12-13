use super::*;
use model::{ActiveSurface, AppMode, AppState, SidebarMode, ToolSlot};

#[test]
fn test_f001_f002_shell_sidebar_and_modes() {
    let mut s = AppState::default_new();
    assert_eq!(s.mode, AppMode::Browse);
    assert_eq!(s.sidebar_mode, SidebarMode::Expanded);
    engine::apply_intent(&mut s, r#"{"type":"set_mode","mode":"work"}"#).unwrap();
    assert_eq!(s.mode, AppMode::Work);
    assert_eq!(s.active_surface, ActiveSurface::Work);
    assert_eq!(s.sidebar_mode, SidebarMode::Compact);
    engine::apply_intent(&mut s, r#"{"type":"set_sidebar_width","width":320}"#).unwrap();
    assert_eq!(s.sidebar_width, 320);
    engine::apply_intent(&mut s, r#"{"type":"set_sidebar_width","width":999}"#).unwrap();
    assert_eq!(s.sidebar_width, 460);
}

#[test]
fn test_f003_f009_navigation_blocker_and_focus() {
    let mut s = AppState::default_new();
    assert_eq!(
        net::normalize_url_or_search("example.com", "https://duckduckgo.com/?q="),
        "https://example.com"
    );
    assert_eq!(
        net::normalize_url_or_search("rust browser", "https://duckduckgo.com/?q="),
        "https://duckduckgo.com/?q=rust+browser"
    );
    assert_eq!(
        net::normalize_url_or_search("!g kucing", "https://duckduckgo.com/?q="),
        "https://www.google.com/search?q=kucing"
    );
    assert_eq!(
        net::normalize_url_or_search("!d kucing", "google"),
        "https://duckduckgo.com/?q=kucing"
    );
    assert_eq!(
        net::normalize_url_or_search("!b kucing", "duckduckgo"),
        "https://www.bing.com/search?q=kucing"
    );
    assert_eq!(
        net::normalize_url_or_search("!br kucing", "duckduckgo"),
        "https://search.brave.com/search?q=kucing"
    );
    assert_eq!(
        net::normalize_url_or_search("kucing", "https://kagi.com/search?q={query}"),
        "https://kagi.com/search?q=kucing"
    );
    engine::apply_intent(&mut s, r#"{"type":"navigate","url":"https://doubleclick.net/ad"}"#).unwrap();
    assert_eq!(s.total_blocked, 1);
    engine::apply_intent(&mut s, r#"{"type":"blocker_toggle_site","domain":"doubleclick.net"}"#).unwrap();
    assert!(s.paused_blocker_domains.contains(&"doubleclick.net".to_string()));
    engine::apply_intent(&mut s, r#"{"type":"focus_toggle"}"#).unwrap();
    assert!(s.focus.active);
    engine::apply_intent(&mut s, r#"{"type":"navigate","url":"https://reddit.com"}"#).unwrap();
    assert!(s.status_notice.contains("Blocked by Focus Round"));
}

#[test]
fn test_f004_f005_tabs_spaces_split_bookmarks() {
    let mut s = AppState::default_new();
    engine::apply_intent(&mut s, r#"{"type":"tab_new","url":"https://example.org"}"#).unwrap();
    assert_eq!(s.tabs.len(), 2);
    let tid = s.active_tab_id.clone();
    engine::apply_intent(&mut s, &format!(r#"{{"type":"tab_pin","id":"{tid}"}}"#)).unwrap();
    engine::apply_intent(&mut s, &format!(r#"{{"type":"tab_sleep","id":"{tid}"}}"#)).unwrap();
    assert!(s.tabs.iter().find(|t| t.id == tid).unwrap().pinned);
    assert!(s.tabs.iter().find(|t| t.id == tid).unwrap().sleeping);
    engine::apply_intent(&mut s, &format!(r#"{{"type":"split_toggle","id":"{tid}"}}"#)).unwrap();
    assert_eq!(s.split_tab_id.as_deref(), Some(tid.as_str()));
    engine::apply_intent(&mut s, r#"{"type":"bookmark_toggle"}"#).unwrap();
    assert_eq!(s.bookmarks.len(), 1);
    engine::apply_intent(&mut s, r#"{"type":"space_new","name":"Dev"}"#).unwrap();
    assert_eq!(s.spaces.len(), 3);
    let dev_sp = s.active_space_id.clone();

    engine::apply_intent(&mut s, &format!(r#"{{"type":"tab_duplicate","id":"{tid}"}}"#)).unwrap();
    assert_eq!(s.tabs.len(), 3);
    let dup_id = s.active_tab_id.clone();
    assert_ne!(dup_id, tid);
    assert_eq!(s.tabs.iter().find(|t| t.id == dup_id).unwrap().url, "https://example.org");

    engine::apply_intent(&mut s, &format!(r#"{{"type":"tab_move_space","id":"{dup_id}","space_id":"{dev_sp}"}}"#)).unwrap();
    assert_eq!(s.tabs.iter().find(|t| t.id == dup_id).unwrap().space_id, dev_sp);

    engine::apply_intent(&mut s, &format!(r#"{{"type":"tab_copy_link","id":"{dup_id}"}}"#)).unwrap();
    assert_eq!(s.clipboard_text, "https://example.org");
    assert_eq!(s.clipboard_seq, 1);

    engine::apply_intent(&mut s, &format!(r#"{{"type":"tab_close","id":"{dup_id}"}}"#)).unwrap();
    assert_eq!(s.tabs.len(), 2);
    assert_eq!(s.closed_tabs.len(), 1);
    engine::apply_intent(&mut s, r#"{"type":"tab_reopen"}"#).unwrap();
    assert_eq!(s.tabs.len(), 3);
    assert_eq!(s.closed_tabs.len(), 0);
    assert_eq!(s.active_tab().unwrap().url, "https://example.org");

    let first_id = s.tabs[0].id.clone();
    engine::apply_intent(&mut s, &format!(r#"{{"type":"tab_close_below","id":"{first_id}"}}"#)).unwrap();
    assert_eq!(s.tabs.len(), 1);
    assert_eq!(s.closed_tabs.len(), 2);

    engine::apply_intent(&mut s, r#"{"type":"tab_new","url":"https://a.example"}"#).unwrap();
    engine::apply_intent(&mut s, r#"{"type":"tab_new","url":"https://b.example"}"#).unwrap();
    let keep_id = s.active_tab_id.clone();
    engine::apply_intent(&mut s, &format!(r#"{{"type":"tab_close_others","id":"{keep_id}"}}"#)).unwrap();
    assert_eq!(s.tabs.len(), 1);
    assert_eq!(s.tabs[0].id, keep_id);
}

#[test]
fn test_f006_profiles_and_private_isolation() {
    let mut s = AppState::default_new();
    engine::apply_intent(&mut s, r#"{"type":"profile_create","name":"Incognito","is_private":true}"#).unwrap();
    assert!(s.is_private());
    engine::apply_intent(&mut s, r#"{"type":"private_close"}"#).unwrap();
    assert!(!s.is_private());
    assert_eq!(s.active_profile_id, "default");
    engine::apply_intent(&mut s, r#"{"type":"profile_delete","id":"default"}"#).unwrap();
    assert_eq!(s.profiles.len(), 1);
}

#[test]
fn test_f008_f010_f011_f012_launcher_tasks_notes_history() {
    let mut s = AppState::default_new();
    engine::apply_intent(&mut s, r#"{"type":"launcher_toggle"}"#).unwrap();
    assert!(s.launcher_open);
    engine::apply_intent(&mut s, r#"{"type":"task_add","title":"Call Anna tomorrow","source_url":"https://example.com"}"#).unwrap();
    assert_eq!(s.tasks.len(), 1);
    assert_eq!(s.tasks[0].list, "upcoming");
    engine::apply_intent(&mut s, r#"{"type":"note_save","id":"","title":"Design","content":"Hello **md**"}"#).unwrap();
    assert_eq!(s.notes.len(), 1);
    engine::apply_intent(&mut s, r#"{"type":"download_add","url":"https://example.com/file.zip"}"#).unwrap();
    assert_eq!(s.downloads.len(), 1);
    engine::apply_intent(&mut s, r#"{"type":"history_clear"}"#).unwrap();
    assert!(s.history.is_empty());
}

#[test]
fn test_f014_f015_f016_f017_f018_ask_work_ext_mini_settings_onboarding() {
    let mut s = AppState::default_new();
    engine::apply_intent(&mut s, r#"{"type":"set_tool_slot","slot":"ask"}"#).unwrap();
    assert_eq!(s.tool_slot, ToolSlot::Ask);
    engine::apply_intent(&mut s, r#"{"type":"ask_send","prompt":"Summarize"}"#).unwrap();
    assert_eq!(s.ask_messages.len(), 2);
    engine::apply_intent(&mut s, r#"{"type":"ask_continue_in_work"}"#).unwrap();
    assert_eq!(s.mode, AppMode::Work);
    engine::apply_intent(&mut s, r#"{"type":"work_start","objective":"Compare tools"}"#).unwrap();
    assert!(s.work.pending_approval.is_some());
    engine::apply_intent(&mut s, r#"{"type":"work_approve","approved":true}"#).unwrap();
    assert_eq!(s.work.status, "completed");

    engine::apply_intent(&mut s, r#"{"type":"mini_open","url":"https://example.com"}"#).unwrap();
    let mid = s.mini_windows[0].id.clone();
    engine::apply_intent(&mut s, &format!(r#"{{"type":"mini_promote","id":"{mid}"}}"#)).unwrap();
    assert!(s.mini_windows.is_empty());

    engine::apply_intent(&mut s, r#"{"type":"ext_toggle","id":"ext-darkreader"}"#).unwrap();
    engine::apply_intent(&mut s, r#"{"type":"setting_set","key":"ui.theme","value":"dark"}"#).unwrap();
    assert_eq!(s.settings.get("ui.theme").map(String::as_str), Some("dark"));
    engine::apply_intent(&mut s, r#"{"type":"onboarding_finish","theme":"light"}"#).unwrap();
    assert_eq!(s.settings.get("ui.theme").map(String::as_str), Some("light"));
}

#[test]
fn test_button_intents_roundtrip() {
    let mut s = AppState::default_new();
    // Ask panel (topbar Ask button)
    engine::apply_intent(&mut s, r#"{"type":"set_tool_slot","slot":"ask"}"#).unwrap();
    assert_eq!(s.tool_slot, ToolSlot::Ask);
    engine::apply_intent(&mut s, r#"{"type":"set_tool_slot","slot":"ask"}"#).unwrap();
    assert_eq!(s.tool_slot, ToolSlot::None);
    // Notes panel
    engine::apply_intent(&mut s, r#"{"type":"set_tool_slot","slot":"notes"}"#).unwrap();
    assert_eq!(s.tool_slot, ToolSlot::Notes);
    engine::apply_intent(&mut s, r#"{"type":"set_tool_slot","slot":"none"}"#).unwrap();
    assert_eq!(s.tool_slot, ToolSlot::None);
    // Work mode
    engine::apply_intent(&mut s, r#"{"type":"set_mode","mode":"work"}"#).unwrap();
    assert_eq!(s.mode, AppMode::Work);
    engine::apply_intent(&mut s, r#"{"type":"set_mode","mode":"browse"}"#).unwrap();
    assert_eq!(s.mode, AppMode::Browse);
    // Focus toggle
    assert!(!s.focus.active);
    engine::apply_intent(&mut s, r#"{"type":"focus_toggle"}"#).unwrap();
    assert!(s.focus.active);
    assert!(s.focus.remaining_secs > 0);
    engine::apply_intent(&mut s, r#"{"type":"focus_toggle"}"#).unwrap();
    assert!(!s.focus.active);
    // Star/bookmark needs a real page
    engine::apply_intent(&mut s, r#"{"type":"navigate","url":"https://example.com"}"#).unwrap();
    assert_eq!(s.bookmarks.len(), 0);
    engine::apply_intent(&mut s, r#"{"type":"bookmark_toggle"}"#).unwrap();
    assert_eq!(s.bookmarks.len(), 1);
    engine::apply_intent(&mut s, r#"{"type":"bookmark_toggle"}"#).unwrap();
    assert_eq!(s.bookmarks.len(), 0);
    // Split view with a second tab
    engine::apply_intent(&mut s, r#"{"type":"tab_new"}"#).unwrap();
    let other = s.tabs.iter().find(|t| t.id != s.active_tab_id).map(|t| t.id.clone()).unwrap();
    engine::apply_intent(&mut s, &format!(r#"{{"type":"split_toggle","id":"{other}"}}"#)).unwrap();
    assert_eq!(s.split_tab_id.as_deref(), Some(other.as_str()));
    // Settings control (theme)
    engine::apply_intent(&mut s, r#"{"type":"setting_set","key":"ui.theme","value":"dark"}"#).unwrap();
    assert_eq!(s.settings.get("ui.theme").map(String::as_str), Some("dark"));
    // Blocker global toggle
    engine::apply_intent(&mut s, r#"{"type":"blocker_toggle_global"}"#).unwrap();
    // Surfaces used by sidebar tray buttons
    for surf in ["history", "downloads", "tasks", "notes", "time", "extensions", "settings"] {
        engine::apply_intent(&mut s, &format!(r#"{{"type":"set_surface","surface":"{surf}"}}"#)).unwrap();
    }
    // Launcher
    engine::apply_intent(&mut s, r#"{"type":"launcher_toggle"}"#).unwrap();
}

#[test]
fn test_agent_tab_open_reuse_and_user_tab_unchanged() {
    let mut s = AppState::default_new();
    engine::apply_intent(&mut s, r#"{"type":"navigate","url":"https://user.example/page"}"#).unwrap();
    let user_id = s.active_tab_id.clone();

    let (resp, changed) = agent::handle_command(&mut s, "open-agent https://agent.example/start");
    assert!(changed);
    assert!(resp.contains(r#""agent":true"#), "{resp}");
    assert!(resp.contains(r#""label":"Agent""#), "{resp}");
    // Agent tab shows alone as active; the user tab is untouched
    // in the sidebar and never beside it in a split pane.
    let agent_id = s.agent_tab().unwrap().id.clone();
    assert_ne!(agent_id, user_id);
    assert_eq!(s.active_tab_id, agent_id);
    assert_eq!(s.split_tab_id, None);
    assert_eq!(s.tabs.iter().find(|t| t.id == user_id).unwrap().url, "https://user.example/page");
    assert_eq!(s.agent_tab().unwrap().url, "https://agent.example/start");
    assert_eq!(s.tabs.iter().filter(|t| t.agent).count(), 1);

    // Reuse: a second open-agent navigates the same agent tab.
    let tab_count = s.tabs.len();
    let (resp, changed) = agent::handle_command(&mut s, "open-agent https://agent.example/next");
    assert!(changed);
    assert!(resp.contains(&agent_id), "{resp}");
    assert_eq!(s.tabs.len(), tab_count);
    assert_eq!(s.agent_tab().unwrap().url, "https://agent.example/next");
    assert_eq!(s.active_tab_id, agent_id);
    assert_eq!(s.tabs.iter().find(|t| t.id == user_id).unwrap().url, "https://user.example/page");

    // tabs output carries the agent flag and label.
    let (resp, _) = agent::handle_command(&mut s, "tabs");
    assert!(resp.contains(r#""agent":true,"label":"Agent""#), "{resp}");
    assert!(resp.contains(r#""agent":false,"label":"""#), "{resp}");

    // Plain open is agent-only too: it navigates the agent tab
    // and never the user tab.
    let (_, changed) = agent::handle_command(&mut s, "open https://agent.example/plain");
    assert!(changed);
    assert_eq!(s.agent_tab().unwrap().url, "https://agent.example/plain");
    assert_eq!(s.active_tab_id, agent_id);
    assert_eq!(s.tabs.iter().find(|t| t.id == user_id).unwrap().url, "https://user.example/page");
}

#[test]
fn test_agent_cursor_click_js_overlay() {
    let js = agent::click_page_js(2, true);
    assert!(js.contains("cariin-agent-cursor"), "{js}");
    assert!(js.contains("pointer-events:none"), "{js}");
    assert!(js.contains("tag.textContent='Agent'"), "{js}");
    assert!(!js.contains("innerHTML"), "{js}");
    assert!(js.contains("#f59e0b"), "{js}");
    assert!(js.contains("1400ms"), "{js}");
    assert!(js.contains("els[2]"), "{js}");
    assert!(js.contains("el.click()"), "{js}");
    // The click fires from the cursor arrival callback, not inline.
    assert!(js.contains("cariinAgentCursor(x,y,function(){el.click();})"), "{js}");

    // Default click has no cursor overlay and no glide delay.
    let plain = agent::click_page_js(2, false);
    assert!(!plain.contains("cariin-agent-cursor"), "{plain}");
    assert!(plain.contains("el.click()"), "{plain}");
    let (r, c, t) = agent::parse_click_arg("@p3");
    assert_eq!(r, "@p3");
    assert!(!c || agent::agent_cursor_env());
    assert!(t, "trusted native click is the default");
    let (r, c, t) = agent::parse_click_arg("--cursor @p3");
    assert_eq!((r, c, t), ("@p3", true, true));
    let (r, c, t) = agent::parse_click_arg("--no-cursor --no-trusted @e2");
    assert_eq!((r, c, t), ("@e2", false, false));
    let probe = agent::click_probe_js(4, false);
    assert!(probe.contains("els[4]"), "{probe}");
    assert!(probe.contains("getBoundingClientRect"), "{probe}");
    assert!(!probe.contains("el.click()"), "probe must not DOM-click: {probe}");

    let shell_js = agent::shell_cursor_js("Shield");
    assert!(shell_js.contains("cariin-agent-cursor"), "{shell_js}");
    assert!(shell_js.contains("pointer-events:none"), "{shell_js}");
    assert!(shell_js.contains(r#""Shield""#), "{shell_js}");
}

#[test]
fn test_agent_panel_vault_record_monitor_cursor() {
    let dir = std::env::temp_dir().join(format!("cariin-vault-test-{}", std::process::id()));
    std::env::set_var("CARIIN_VAULT_DIR", &dir);
    let mut s = AppState::default_new();
    engine::apply_intent(&mut s, r#"{"type":"set_surface","surface":"settings","section":"agent"}"#).unwrap();
    assert_eq!(s.active_surface, ActiveSurface::Settings);
    assert_eq!(s.settings_section, "agent");
    engine::apply_intent(&mut s, r#"{"type":"vault_add","name":"guitest","username":"guiuser","password":"guipass123"}"#).unwrap();
    assert!(s.status_notice.contains("Vault entry saved"), "{}", s.status_notice);
    let entries = vault::vault_load();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].name, "guitest");
    assert_eq!(entries[0].username, "guiuser");
    let projected = engine::project_state_json(&s);
    assert!(projected.contains("guitest"), "{projected}");
    assert!(!projected.contains("guipass123"), "password leaked into projection");
    engine::apply_intent(&mut s, r#"{"type":"vault_remove","name":"guitest"}"#).unwrap();
    assert!(vault::vault_load().is_empty());
    engine::apply_intent(&mut s, r#"{"type":"setting_set","key":"agent.cursor","value":"true"}"#).unwrap();
    assert_eq!(s.settings.get("agent.cursor").map(String::as_str), Some("true"));
    engine::apply_intent(&mut s, r#"{"type":"monitor_start","url":""}"#).unwrap();
    assert!(s.status_notice.contains("URL is required"));
    std::env::remove_var("CARIIN_VAULT_DIR");
    let _ = std::fs::remove_dir_all(&dir);
}
