use std::time::{SystemTime, UNIX_EPOCH};

use crate::json::{self, JsonVal};
use crate::model::{
    ActiveSurface, AppMode, AppState, BookmarkItem, ClosedTab, DownloadItem, ExtensionItem,
    HistoryItem, KeptSite, MiniWindow, NoteItem, Profile, SidebarMode, Space, TabItem, TaskItem,
    ToolSlot, WorkCard, WorkStep,
};
use crate::net;
use crate::store;

fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

fn next_id(prefix: &str) -> String {
    static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    format!("{prefix}-{}-{n}", now_secs())
}

fn push_closed_tab(state: &mut AppState, tab: &TabItem) {
    state.closed_tabs.push(ClosedTab {
        profile_id: tab.profile_id.clone(),
        space_id: tab.space_id.clone(),
        title: tab.title.clone(),
        url: tab.url.clone(),
    });
    if state.closed_tabs.len() > 20 {
        let excess = state.closed_tabs.len() - 20;
        state.closed_tabs.drain(0..excess);
    }
}

fn ensure_active_tab(state: &mut AppState) {
    if let Some(sid) = &state.split_tab_id {
        if !state.tabs.iter().any(|t| t.id == *sid) {
            state.split_tab_id = None;
        }
    }
    let pid = state.active_profile_id.clone();
    if !state.tabs.iter().any(|t| t.id == state.active_tab_id && t.profile_id == pid) {
        if let Some(first) = state.tabs.iter().find(|t| t.profile_id == pid) {
            state.active_tab_id = first.id.clone();
        } else {
            let nid = next_id("tab");
            state.tabs.push(TabItem {
                id: nid.clone(),
                profile_id: pid,
                space_id: state.active_space_id.clone(),
                title: "New Tab".into(),
                url: "cariin://newtab".into(),
                pinned: false,
                folder: String::new(),
                sleeping: false,
                blocked_count: 0,
                can_back: false,
                can_forward: false,
                agent: false,
            });
            state.active_tab_id = nid;
        }
    }
}

pub fn apply_intent(state: &mut AppState, body: &str) -> Result<(), String> {
    let val = json::parse(body).ok_or_else(|| "invalid JSON".to_string())?;
    let obj = val.as_obj().ok_or_else(|| "expected JSON object".to_string())?;
    let kind = obj.get("type").and_then(JsonVal::as_str).ok_or_else(|| "missing type".to_string())?;
    let str_arg = |k: &str| -> String { obj.get(k).and_then(JsonVal::as_str).unwrap_or("").to_string() };

    match kind {
        "set_mode" => {
            if str_arg("mode") == "work" {
                state.mode = AppMode::Work;
                state.active_surface = ActiveSurface::Work;
                state.sidebar_mode = SidebarMode::Compact;
                state.tool_slot = ToolSlot::None;
            } else {
                state.mode = AppMode::Browse;
                state.active_surface = ActiveSurface::Web;
                state.sidebar_mode = SidebarMode::Expanded;
            }
        }
        "set_sidebar_mode" => {
            state.sidebar_mode = match str_arg("mode").as_str() {
                "compact" => SidebarMode::Compact,
                "hidden" => SidebarMode::Hidden,
                _ => SidebarMode::Expanded,
            };
        }
        "set_sidebar_width" => {
            if let Some(w) = obj.get("width").and_then(JsonVal::as_u64) {
                state.sidebar_width = (w as u32).clamp(180, 460);
            }
        }
        "set_surface" => {
            let section = str_arg("section");
            if !section.is_empty() {
                state.settings_section = section;
            }
            state.active_surface = match str_arg("surface").as_str() {
                "settings" => ActiveSurface::Settings,
                "library" => ActiveSurface::Library,
                "history" => ActiveSurface::History,
                "downloads" => ActiveSurface::Downloads,
                "tasks" => ActiveSurface::Tasks,
                "notes" => ActiveSurface::Notes,
                "time" => ActiveSurface::Time,
                "extensions" => ActiveSurface::Extensions,
                "work" => ActiveSurface::Work,
                "onboarding" => ActiveSurface::Onboarding,
                _ => ActiveSurface::Web,
            };
        }
        "set_tool_slot" => {
            let slot = str_arg("slot");
            state.tool_slot = match slot.as_str() {
                "ask" => if state.tool_slot == ToolSlot::Ask { ToolSlot::None } else { ToolSlot::Ask },
                "notes" => if state.tool_slot == ToolSlot::Notes { ToolSlot::None } else { ToolSlot::Notes },
                _ => ToolSlot::None,
            };
        }
        "navigate" => {
            let raw = str_arg("url");
            if raw.trim().is_empty() {
                state.status_notice = "Empty URL ignored".into();
                return Ok(());
            }
            let engine = state.settings.get("search.engine").cloned().unwrap_or_else(|| "https://duckduckgo.com/?q=".into());
            let target = net::normalize_url_or_search(&raw, &engine);
            let domain = net::extract_domain(&target);
            let blocker_on = state.active_profile().is_some_and(|p| p.blocker_enabled);

            if net::is_focus_blocked(&domain, state.focus.active, &state.focus.blocked_domains) {
                state.status_notice = format!("Blocked by Focus Round: {domain}");
                return Ok(());
            }
            if net::is_blocked_domain(&domain, blocker_on, &state.paused_blocker_domains) {
                state.total_blocked += 1;
                if let Some(tab) = state.tabs.iter_mut().find(|t| t.id == state.active_tab_id) {
                    tab.blocked_count += 1;
                }
                state.status_notice = format!("Blocked tracker/ad domain: {domain}");
                return Ok(());
            }

            let pid = state.active_profile_id.clone();
            let is_priv = state.is_private();
            if let Some(tab) = state.tabs.iter_mut().find(|t| t.id == state.active_tab_id) {
                tab.sleeping = false;
                tab.url = target.clone();
                if target == "cariin://newtab" {
                    tab.title = "New Tab".into();
                } else {
                    tab.title = domain.clone();
                }
            }
            if !is_priv && target != "cariin://newtab" {
                state.history.insert(0, HistoryItem {
                    id: next_id("hist"),
                    profile_id: pid,
                    title: domain.clone(),
                    url: target,
                    visited_at: now_secs(),
                });
                if !domain.is_empty() {
                    *state.time_by_domain.entry(domain).or_insert(0) += 60;
                }
            }
            state.active_surface = ActiveSurface::Web;
            state.nav_seq += 1;
            state.status_notice.clear();
        }
        "agent_open" => {
            // Open or reuse the agent tab and show it alone as
            // the active tab. The user's tabs stay in the sidebar
            // untouched; the agent tab never opens beside them
            // in a split pane.
            let raw = str_arg("url");
            if raw.trim().is_empty() {
                state.status_notice = "Empty URL ignored".into();
                return Ok(());
            }
            let engine = state.settings.get("search.engine").cloned().unwrap_or_else(|| "https://duckduckgo.com/?q=".into());
            let target = net::normalize_url_or_search(&raw, &engine);
            let domain = net::extract_domain(&target);
            let blocker_on = state.active_profile().is_some_and(|p| p.blocker_enabled);
            if net::is_focus_blocked(&domain, state.focus.active, &state.focus.blocked_domains) {
                state.status_notice = format!("Blocked by Focus Round: {domain}");
                return Ok(());
            }
            if net::is_blocked_domain(&domain, blocker_on, &state.paused_blocker_domains) {
                state.total_blocked += 1;
                state.status_notice = format!("Blocked tracker/ad domain: {domain}");
                return Ok(());
            }
            let pid = state.active_profile_id.clone();
            let is_priv = state.is_private();
            let agent_id = match state.tabs.iter().position(|t| t.agent && t.profile_id == pid) {
                Some(pos) => {
                    let tab = &mut state.tabs[pos];
                    tab.sleeping = false;
                    tab.url = target.clone();
                    tab.title = if target == "cariin://newtab" {
                        "Agent".into()
                    } else {
                        format!("Agent: {domain}")
                    };
                    tab.id.clone()
                }
                None => {
                    let id = next_id("tab");
                    state.tabs.push(TabItem {
                        id: id.clone(),
                        profile_id: pid.clone(),
                        space_id: state.active_space_id.clone(),
                        title: if target == "cariin://newtab" {
                            "Agent".into()
                        } else {
                            format!("Agent: {domain}")
                        },
                        url: target.clone(),
                        pinned: false,
                        folder: String::new(),
                        sleeping: false,
                        blocked_count: 0,
                        can_back: false,
                        can_forward: false,
                        agent: true,
                    });
                    id
                }
            };
            state.active_tab_id = agent_id;
            state.split_tab_id = None;
            state.active_surface = ActiveSurface::Web;
            if !is_priv && target != "cariin://newtab" {
                state.history.insert(0, HistoryItem {
                    id: next_id("hist"),
                    profile_id: pid,
                    title: domain.clone(),
                    url: target,
                    visited_at: now_secs(),
                });
                if !domain.is_empty() {
                    *state.time_by_domain.entry(domain).or_insert(0) += 60;
                }
            }
            state.active_surface = ActiveSurface::Web;
            state.nav_seq += 1;
            state.status_notice.clear();
        }
        "webview_meta" => {
            let url = str_arg("url");
            let title = str_arg("title");
            let can_back = obj.get("can_back").and_then(JsonVal::as_bool).unwrap_or(false);
            let can_forward = obj.get("can_forward").and_then(JsonVal::as_bool).unwrap_or(false);
            if let Some(tab) = state.tabs.iter_mut().find(|t| t.id == state.active_tab_id) {
                if !url.is_empty() && tab.url != "cariin://newtab" { tab.url = url; }
                if !title.is_empty() && tab.url != "cariin://newtab" { tab.title = title; }
                tab.can_back = can_back;
                tab.can_forward = can_forward;
            }
        }
        "nav_back" => { state.back_seq += 1; }
        "nav_forward" => { state.forward_seq += 1; }
        "nav_reload" => { state.reload_seq += 1; }
        "set_find" => { state.find_query = str_arg("query"); }
        "tab_new" => {
            let id = next_id("tab");
            let url = { let u = str_arg("url"); if u.is_empty() { "cariin://newtab".into() } else { u } };
            let title = if url == "cariin://newtab" { "New Tab".into() } else { net::extract_domain(&url) };
            state.tabs.push(TabItem {
                id: id.clone(),
                profile_id: state.active_profile_id.clone(),
                space_id: state.active_space_id.clone(),
                title,
                url,
                pinned: false,
                folder: String::new(),
                sleeping: false,
                blocked_count: 0,
                can_back: false,
                can_forward: false,
                agent: false,
            });
            state.active_tab_id = id;
            state.active_surface = ActiveSurface::Web;
            state.nav_seq += 1;
        }
        "tab_select" => {
            let id = str_arg("id");
            if let Some(tab) = state.tabs.iter_mut().find(|t| t.id == id) {
                tab.sleeping = false;
                state.active_tab_id = id;
                state.active_surface = ActiveSurface::Web;
                state.nav_seq += 1;
            }
        }
        "tab_close" => {
            let id = str_arg("id");
            if let Some(pos) = state.tabs.iter().position(|t| t.id == id) {
                let removed = state.tabs.remove(pos);
                push_closed_tab(state, &removed);
            }
            if state.split_tab_id.as_deref() == Some(&id) { state.split_tab_id = None; }
            ensure_active_tab(state);
            state.nav_seq += 1;
        }
        "tab_reload" => {
            let id = str_arg("id");
            if id.is_empty() || id == state.active_tab_id {
                state.reload_seq += 1;
            } else if let Some(tab) = state.tabs.iter_mut().find(|t| t.id == id) {
                tab.sleeping = false;
                state.active_tab_id = id;
                state.active_surface = ActiveSurface::Web;
                state.nav_seq += 1;
                state.reload_seq += 1;
            }
        }
        "tab_duplicate" => {
            let id = str_arg("id");
            if let Some(pos) = state.tabs.iter().position(|t| t.id == id) {
                let orig = state.tabs[pos].clone();
                let new_id = next_id("tab");
                state.tabs.insert(pos + 1, TabItem {
                    id: new_id.clone(),
                    profile_id: orig.profile_id,
                    space_id: orig.space_id,
                    title: orig.title,
                    url: orig.url,
                    pinned: false,
                    folder: orig.folder,
                    sleeping: false,
                    blocked_count: 0,
                    can_back: false,
                    can_forward: false,
                    agent: false,
                });
                state.active_tab_id = new_id;
                state.active_surface = ActiveSurface::Web;
                state.nav_seq += 1;
            }
        }
        "tab_copy_link" => {
            let id = str_arg("id");
            let target = if id.is_empty() {
                state.active_tab().cloned()
            } else {
                state.tabs.iter().find(|t| t.id == id).cloned()
            };
            if let Some(tab) = target {
                state.clipboard_text = tab.url.clone();
                state.clipboard_seq += 1;
                state.status_notice = format!("Copied link: {}", tab.url);
            }
        }
        "tab_move_space" => {
            let id = str_arg("id");
            let space_id = str_arg("space_id");
            if state.spaces.iter().any(|s| s.id == space_id) {
                if let Some(tab) = state.tabs.iter_mut().find(|t| t.id == id) {
                    tab.space_id = space_id;
                    state.status_notice = "Moved tab to space".into();
                }
            }
        }
        "tab_close_others" => {
            let id = str_arg("id");
            let pid = state.active_profile_id.clone();
            if state.tabs.iter().any(|t| t.id == id && t.profile_id == pid) {
                let to_close: Vec<TabItem> = state
                    .tabs
                    .iter()
                    .filter(|t| t.profile_id == pid && t.id != id)
                    .cloned()
                    .collect();
                for t in &to_close {
                    push_closed_tab(state, t);
                }
                state.tabs.retain(|t| t.profile_id != pid || t.id == id);
                state.active_tab_id = id;
                ensure_active_tab(state);
                state.nav_seq += 1;
            }
        }
        "tab_close_below" => {
            let id = str_arg("id");
            let pid = state.active_profile_id.clone();
            if let Some(pos) = state.tabs.iter().position(|t| t.id == id && t.profile_id == pid) {
                let to_close: Vec<TabItem> = state.tabs[pos + 1..]
                    .iter()
                    .filter(|t| t.profile_id == pid)
                    .cloned()
                    .collect();
                for t in &to_close {
                    push_closed_tab(state, t);
                }
                let mut idx = 0;
                state.tabs.retain(|t| {
                    let keep = idx <= pos || t.profile_id != pid;
                    idx += 1;
                    keep
                });
                ensure_active_tab(state);
                state.nav_seq += 1;
            }
        }
        "tab_reopen" => {
            let pid = state.active_profile_id.clone();
            if let Some(pos) = state.closed_tabs.iter().rposition(|c| c.profile_id == pid) {
                let closed = state.closed_tabs.remove(pos);
                let new_id = next_id("tab");
                let space_id = if state.spaces.iter().any(|s| s.id == closed.space_id) {
                    closed.space_id
                } else {
                    state.active_space_id.clone()
                };
                state.tabs.push(TabItem {
                    id: new_id.clone(),
                    profile_id: pid,
                    space_id,
                    title: closed.title,
                    url: closed.url,
                    pinned: false,
                    folder: String::new(),
                    sleeping: false,
                    blocked_count: 0,
                    can_back: false,
                    can_forward: false,
                    agent: false,
                });
                state.active_tab_id = new_id;
                state.active_surface = ActiveSurface::Web;
                state.nav_seq += 1;
            } else {
                state.status_notice = "No closed tabs to reopen".into();
            }
        }
        "tab_pin" => {
            let id = str_arg("id");
            if let Some(t) = state.tabs.iter_mut().find(|t| t.id == id) { t.pinned = !t.pinned; }
        }
        "tab_sleep" => {
            let id = str_arg("id");
            if let Some(t) = state.tabs.iter_mut().find(|t| t.id == id) { t.sleeping = !t.sleeping; }
        }
        "tab_folder" => {
            let id = str_arg("id");
            let folder = str_arg("folder");
            if let Some(t) = state.tabs.iter_mut().find(|t| t.id == id) { t.folder = folder; }
        }
        "space_new" => {
            let name = str_arg("name");
            if !name.trim().is_empty() {
                let id = next_id("space");
                state.spaces.push(Space { id: id.clone(), profile_id: state.active_profile_id.clone(), name });
                state.active_space_id = id;
            }
        }
        "space_select" => {
            let id = str_arg("id");
            if state.spaces.iter().any(|s| s.id == id) { state.active_space_id = id; }
        }
        "split_toggle" => {
            let id = str_arg("id");
            if id.is_empty() || state.split_tab_id.as_deref() == Some(&id) { state.split_tab_id = None; }
            else { state.split_tab_id = Some(id); }
        }
        "kept_add" => {
            let url = str_arg("url");
            let title = str_arg("title");
            let pid = state.active_profile_id.clone();
            if !url.is_empty() && !state.kept_sites.iter().any(|k| k.profile_id == pid && k.url == url) {
                state.kept_sites.push(KeptSite {
                    id: next_id("kept"), profile_id: pid,
                    title: if title.is_empty() { net::extract_domain(&url) } else { title }, url,
                });
            }
        }
        "bookmark_toggle" => {
            let pid = state.active_profile_id.clone();
            let id = str_arg("id");
            let target_id = if id.is_empty() { state.active_tab_id.as_str() } else { id.as_str() };
            if let Some(tab) = state.tabs.iter().find(|t| t.id == target_id).cloned() {
                if tab.url != "cariin://newtab" {
                    if let Some(pos) = state.bookmarks.iter().position(|b| b.profile_id == pid && b.url == tab.url) {
                        state.bookmarks.remove(pos);
                    } else {
                        state.bookmarks.push(BookmarkItem { id: next_id("bm"), profile_id: pid, title: tab.title, url: tab.url });
                    }
                }
            }
        }
        "profile_create" => {
            let name = str_arg("name");
            let is_private = obj.get("is_private").and_then(JsonVal::as_bool).unwrap_or(false);
            if !name.trim().is_empty() {
                let pid = next_id("prof");
                let sid = next_id("space");
                let tid = next_id("tab");
                state.profiles.push(Profile { id: pid.clone(), name, is_private, theme: "system".into(), blocker_enabled: true, onboarding_done: true });
                state.spaces.push(Space { id: sid.clone(), profile_id: pid.clone(), name: "General".into() });
                state.tabs.push(TabItem {
                    id: tid.clone(), profile_id: pid.clone(), space_id: sid.clone(),
                    title: "New Tab".into(), url: "cariin://newtab".into(),
                    pinned: false, folder: String::new(), sleeping: false,
                    blocked_count: 0, can_back: false, can_forward: false,
                    agent: false,
                });
                state.active_profile_id = pid;
                state.active_space_id = sid;
                state.active_tab_id = tid;
                state.nav_seq += 1;
            }
        }
        "profile_switch" => {
            let pid = str_arg("id");
            if state.profiles.iter().any(|p| p.id == pid) {
                state.active_profile_id = pid.clone();
                if let Some(sp) = state.spaces.iter().find(|s| s.profile_id == pid) { state.active_space_id = sp.id.clone(); }
                if let Some(tb) = state.tabs.iter().find(|t| t.profile_id == pid) { state.active_tab_id = tb.id.clone(); }
                state.nav_seq += 1;
            }
        }
        "profile_delete" => {
            let pid = str_arg("id");
            if state.profiles.len() <= 1 {
                state.status_notice = "Cannot delete the last remaining profile".into();
                return Ok(());
            }
            if state.active_profile_id == pid {
                if let Some(other) = state.profiles.iter().find(|p| p.id != pid) { state.active_profile_id = other.id.clone(); }
            }
            state.profiles.retain(|p| p.id != pid);
            state.spaces.retain(|s| s.profile_id != pid);
            state.tabs.retain(|t| t.profile_id != pid);
            state.history.retain(|h| h.profile_id != pid);
            state.bookmarks.retain(|b| b.profile_id != pid);
        }
        "private_close" => {
            let priv_ids: Vec<String> = state.profiles.iter().filter(|p| p.is_private).map(|p| p.id.clone()).collect();
            state.profiles.retain(|p| !p.is_private);
            state.tabs.retain(|t| !priv_ids.contains(&t.profile_id));
            state.spaces.retain(|s| !priv_ids.contains(&s.profile_id));
            state.history.retain(|h| !priv_ids.contains(&h.profile_id));
            state.active_profile_id = "default".into();
            if let Some(sp) = state.spaces.iter().find(|s| s.profile_id == "default") { state.active_space_id = sp.id.clone(); }
            if let Some(tb) = state.tabs.iter().find(|t| t.profile_id == "default") { state.active_tab_id = tb.id.clone(); }
            state.nav_seq += 1;
        }
        "launcher_toggle" => { state.launcher_open = !state.launcher_open; }
        "blocker_toggle_global" => {
            let pid = state.active_profile_id.clone();
            if let Some(p) = state.profiles.iter_mut().find(|p| p.id == pid) {
                p.blocker_enabled = !p.blocker_enabled;
                state.settings.insert("privacy.blocker".into(), p.blocker_enabled.to_string());
            }
        }
        "blocker_toggle_site" => {
            let domain = str_arg("domain");
            if !domain.is_empty() {
                if let Some(pos) = state.paused_blocker_domains.iter().position(|d| d == &domain) {
                    state.paused_blocker_domains.remove(pos);
                } else {
                    state.paused_blocker_domains.push(domain);
                }
            }
        }
        "blocker_hide_selector" => {
            let domain = str_arg("domain");
            let selector = str_arg("selector");
            if !domain.is_empty() && !selector.is_empty() {
                state.hidden_selectors.entry(domain).or_default().push(selector);
            }
        }
        "history_clear" => {
            let pid = state.active_profile_id.clone();
            state.history.retain(|h| h.profile_id != pid);
        }
        "download_add" => {
            let url = str_arg("url");
            let filename = url.split('/').next_back().unwrap_or("file.bin").to_string();
            state.downloads.insert(0, DownloadItem {
                id: next_id("dl"), profile_id: state.active_profile_id.clone(),
                filename: if filename.is_empty() { "download.html".into() } else { filename },
                url, status: "completed".into(), progress_pct: 100,
            });
        }
        "download_clear" => {
            let pid = state.active_profile_id.clone();
            state.downloads.retain(|d| d.profile_id != pid);
        }
        "task_add" => {
            let title = str_arg("title");
            if !title.trim().is_empty() {
                let lower = title.to_lowercase();
                let list = if lower.contains("tomorrow") || lower.contains("upcoming") { "upcoming".into() } else { "today".into() };
                let priority = str_arg("priority");
                let source_url = str_arg("source_url");
                state.tasks.insert(0, TaskItem {
                    id: next_id("task"), profile_id: state.active_profile_id.clone(), title, list,
                    priority: if priority.is_empty() { "normal".into() } else { priority },
                    due: if lower.contains("tomorrow") { "Tomorrow".into() } else { "Today".into() },
                    done: false, subtasks: vec![], source_url,
                });
            }
        }
        "task_toggle" => {
            let id = str_arg("id");
            if let Some(t) = state.tasks.iter_mut().find(|t| t.id == id) { t.done = !t.done; }
        }
        "task_subtask" => {
            let id = str_arg("id");
            let sub = str_arg("subtask");
            if !sub.trim().is_empty() {
                if let Some(t) = state.tasks.iter_mut().find(|t| t.id == id) { t.subtasks.push(sub); }
            }
        }
        "note_save" => {
            let id = str_arg("id");
            let title = str_arg("title");
            let content = str_arg("content");
            if !id.is_empty() {
                if let Some(n) = state.notes.iter_mut().find(|n| n.id == id) {
                    n.title = title; n.content = content;
                } else {
                    state.notes.insert(0, NoteItem { id, profile_id: state.active_profile_id.clone(), title, content });
                }
            } else {
                state.notes.insert(0, NoteItem {
                    id: next_id("note"), profile_id: state.active_profile_id.clone(),
                    title: if title.is_empty() { "Untitled Note".into() } else { title }, content,
                });
            }
        }
        "note_delete" => {
            let id = str_arg("id");
            state.notes.retain(|n| n.id != id);
        }
        "focus_toggle" => {
            state.focus.active = !state.focus.active;
            if state.focus.active { state.focus.remaining_secs = state.focus.duration_mins * 60; }
        }
        "ask_send" => {
            let prompt = str_arg("prompt");
            if !prompt.trim().is_empty() {
                let page_ctx = state.active_tab().map_or_default(|t| format!("{} ({})", t.title, t.url));
                let ep = state.settings.get("ai.endpoint").cloned().unwrap_or_default();
                let key = state.settings.get("ai.api_key").cloned().unwrap_or_default();
                let model = state.settings.get("ai.model").cloned().unwrap_or_else(|| "gpt-4o-mini".into());
                let reply = net::ask_ai(&ep, &key, &model, &prompt, &page_ctx);
                state.ask_messages.push(("user".into(), prompt));
                state.ask_messages.push(("assistant".into(), reply));
            }
        }
        "ask_continue_in_work" => {
            let summary = state.ask_messages.last().map(|m| m.1.clone()).unwrap_or_else(|| "Continue browser research in Work".into());
            state.mode = AppMode::Work;
            state.active_surface = ActiveSurface::Work;
            state.sidebar_mode = SidebarMode::Compact;
            state.tool_slot = ToolSlot::None;
            state.work.objective = summary;
            state.work.status = "planned".into();
        }
        "work_start" => {
            let objective = str_arg("objective");
            if !objective.trim().is_empty() {
                state.work.objective = objective.clone();
                state.work.status = "awaiting_approval".into();
                state.work.steps = vec![
                    WorkStep { id: "s1".into(), title: "Gather context from open tabs & history".into(), helper: "Context Helper".into(), status: "done".into() },
                    WorkStep { id: "s2".into(), title: "Analyze options & build comparison".into(), helper: "Research Helper".into(), status: "done".into() },
                    WorkStep { id: "s3".into(), title: "Prepare action plan & tasks".into(), helper: "Planner Helper".into(), status: "pending_approval".into() },
                ];
                state.work.cards = vec![
                    WorkCard { id: "c1".into(), kind: "summary".into(), title: "Objective Brief".into(), body: objective },
                    WorkCard { id: "c2".into(), kind: "table".into(), title: "Comparison Matrix".into(), body: "Option A: Native WebKitGTK | Option B: External Sync".into() },
                ];
                state.work.pending_approval = Some("Approve external action & task creation for this objective?".into());
            }
        }
        "work_approve" => {
            let approved = obj.get("approved").and_then(JsonVal::as_bool).unwrap_or(false);
            state.work.pending_approval = None;
            if approved {
                state.work.status = "completed".into();
                for s in &mut state.work.steps { s.status = "done".into(); }
            } else {
                state.work.status = "cancelled".into();
            }
        }
        "ext_toggle" => {
            let id = str_arg("id");
            if let Some(e) = state.extensions.iter_mut().find(|e| e.id == id) { e.enabled = !e.enabled; }
        }
        "ext_add" => {
            let name = str_arg("name");
            if !name.trim().is_empty() {
                state.extensions.push(ExtensionItem {
                    id: next_id("ext"), name, version: "1.0.0".into(), enabled: true, description: "User-installed extension".into(),
                });
            }
        }
        "mini_open" => {
            let url = str_arg("url");
            if !url.is_empty() {
                state.mini_windows.push(MiniWindow { id: next_id("mini"), title: net::extract_domain(&url), url });
            }
        }
        "mini_promote" => {
            let id = str_arg("id");
            if let Some(pos) = state.mini_windows.iter().position(|m| m.id == id) {
                let mw = state.mini_windows.remove(pos);
                let tid = next_id("tab");
                state.tabs.push(TabItem {
                    id: tid.clone(), profile_id: state.active_profile_id.clone(), space_id: state.active_space_id.clone(),
                    title: mw.title, url: mw.url, pinned: false, folder: String::new(), sleeping: false,
                    blocked_count: 0, can_back: false, can_forward: false,
                    agent: false,
                });
                state.active_tab_id = tid;
                state.active_surface = ActiveSurface::Web;
                state.nav_seq += 1;
            }
        }
        "vault_add" => {
            let name = str_arg("name");
            let username = str_arg("username");
            let password = str_arg("password");
            if name.trim().is_empty() || username.trim().is_empty() || password.is_empty() {
                state.status_notice = "Vault: name, username, and password are required".into();
            } else {
                match crate::vault::vault_add(name.trim(), username.trim(), &password) {
                    Ok(()) => state.status_notice = format!("Vault entry saved: {}", name.trim()),
                    Err(e) => state.status_notice = format!("Vault error: {e}"),
                }
            }
        }
        "vault_remove" => {
            let name = str_arg("name");
            state.status_notice = if crate::vault::vault_remove(&name) {
                format!("Vault entry removed: {name}")
            } else {
                format!("Vault entry not found: {name}")
            };
        }
        "record_start" => {
            let seconds = obj.get("seconds").and_then(JsonVal::as_u64).unwrap_or(10).clamp(1, 600);
            state.status_notice = spawn_cli_job("record", vec![
                "record".into(),
                "--seconds".into(), seconds.to_string(),
                "--interval".into(), "1".into(),
                "--out".into(), job_out_path("recording.mp4"),
            ]);
        }
        "monitor_start" => {
            let url = str_arg("url");
            let interval = obj.get("interval").and_then(JsonVal::as_u64).unwrap_or(10).clamp(1, 3600);
            let count = obj.get("count").and_then(JsonVal::as_u64).unwrap_or(6).clamp(1, 1000);
            if url.trim().is_empty() {
                state.status_notice = "Monitor: URL is required".into();
            } else {
                state.status_notice = spawn_cli_job("monitor", vec![
                    "monitor".into(), url.trim().to_string(),
                    "--interval".into(), interval.to_string(),
                    "--count".into(), count.to_string(),
                ]);
            }
        }
        "setting_set" => {
            let key = str_arg("key");
            let val = str_arg("value");
            if !key.is_empty() { state.settings.insert(key, val); }
        }
        "onboarding_finish" => {
            let theme = str_arg("theme");
            if !theme.is_empty() { state.settings.insert("ui.theme".into(), theme.clone()); }
            let pid = state.active_profile_id.clone();
            if let Some(p) = state.profiles.iter_mut().find(|p| p.id == pid) {
                p.onboarding_done = true;
                if !theme.is_empty() { p.theme = theme; }
            }
            state.active_surface = ActiveSurface::Web;
        }
        _ => return Err(format!("unknown intent: {kind}")),
    }

    if !state.is_private() {
        let _ = store::save_state(state);
    }
    Ok(())
}

// Record and Monitor run the same cariin-cli commands the agent
// uses, in a background thread so the GUI stays responsive.
// Output lands in ~/.dgxo/cariin/last-<job>.log.
fn job_out_path(name: &str) -> String {
    crate::vault::vault_dir().join(name).to_string_lossy().into_owned()
}

fn cli_binary() -> std::path::PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let sibling = dir.join("cariin-cli");
            if sibling.exists() {
                return sibling;
            }
        }
    }
    crate::vault::vault_dir().join("bin/cariin-cli")
}

fn spawn_cli_job(label: &str, args: Vec<String>) -> String {
    let bin = cli_binary();
    if !bin.exists() {
        return format!("{label}: cariin-cli not found at {}", bin.display());
    }
    let log_path = crate::vault::vault_dir().join(format!("last-{label}.log"));
    let label_owned = label.to_string();
    std::thread::spawn(move || {
        let out = std::process::Command::new(&bin).args(&args).output();
        let body = match out {
            Ok(o) => format!(
                "{}{}",
                String::from_utf8_lossy(&o.stdout),
                String::from_utf8_lossy(&o.stderr)
            ),
            Err(e) => format!("failed to run {}: {e}\n", bin.display()),
        };
        let _ = std::fs::create_dir_all(crate::vault::vault_dir());
        let _ = std::fs::write(&log_path, body);
        let _ = label_owned;
    });
    format!("{label} started, output in ~/.dgxo/cariin/last-{label}.log")
}
