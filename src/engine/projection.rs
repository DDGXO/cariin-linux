use crate::json;
use crate::model::{ActiveSurface, AppMode, AppState, SidebarMode, ToolSlot};

pub fn project_state_json(s: &AppState) -> String {
    let mode = match s.mode { AppMode::Browse => "browse", AppMode::Work => "work" };
    let sb_mode = match s.sidebar_mode { SidebarMode::Expanded => "expanded", SidebarMode::Compact => "compact", SidebarMode::Hidden => "hidden" };
    let surface = match s.active_surface {
        ActiveSurface::Web => "web", ActiveSurface::Settings => "settings", ActiveSurface::Library => "library",
        ActiveSurface::History => "history", ActiveSurface::Downloads => "downloads", ActiveSurface::Tasks => "tasks",
        ActiveSurface::Notes => "notes", ActiveSurface::Time => "time", ActiveSurface::Extensions => "extensions",
        ActiveSurface::Work => "work", ActiveSurface::Onboarding => "onboarding",
    };
    let tool = match s.tool_slot { ToolSlot::None => "none", ToolSlot::Ask => "ask", ToolSlot::Notes => "notes" };

    let profs: Vec<String> = s.profiles.iter().map(|p| format!("{{\"id\":{},\"name\":{},\"is_private\":{},\"theme\":{},\"blocker_enabled\":{},\"onboarding_done\":{}}}", json::escape(&p.id), json::escape(&p.name), p.is_private, json::escape(&p.theme), p.blocker_enabled, p.onboarding_done)).collect();
    let spaces: Vec<String> = s.spaces.iter().filter(|sp| sp.profile_id == s.active_profile_id).map(|sp| format!("{{\"id\":{},\"name\":{}}}", json::escape(&sp.id), json::escape(&sp.name))).collect();
    let tabs: Vec<String> = s.tabs.iter().filter(|t| t.profile_id == s.active_profile_id).map(|t| format!("{{\"id\":{},\"space_id\":{},\"title\":{},\"url\":{},\"pinned\":{},\"folder\":{},\"sleeping\":{},\"blocked_count\":{},\"can_back\":{},\"can_forward\":{},\"agent\":{}}}", json::escape(&t.id), json::escape(&t.space_id), json::escape(&t.title), json::escape(&t.url), t.pinned, json::escape(&t.folder), t.sleeping, t.blocked_count, t.can_back, t.can_forward, t.agent)).collect();
    let closed_tabs: Vec<String> = s.closed_tabs.iter().filter(|c| c.profile_id == s.active_profile_id).map(|c| format!("{{\"title\":{},\"url\":{}}}", json::escape(&c.title), json::escape(&c.url))).collect();
    let kept: Vec<String> = s.kept_sites.iter().filter(|k| k.profile_id == s.active_profile_id).map(|k| format!("{{\"id\":{},\"title\":{},\"url\":{}}}", json::escape(&k.id), json::escape(&k.title), json::escape(&k.url))).collect();
    let bms: Vec<String> = s.bookmarks.iter().filter(|b| b.profile_id == s.active_profile_id).map(|b| format!("{{\"id\":{},\"title\":{},\"url\":{}}}", json::escape(&b.id), json::escape(&b.title), json::escape(&b.url))).collect();
    let hist: Vec<String> = s.history.iter().filter(|h| h.profile_id == s.active_profile_id).map(|h| format!("{{\"id\":{},\"title\":{},\"url\":{},\"visited_at\":{}}}", json::escape(&h.id), json::escape(&h.title), json::escape(&h.url), h.visited_at)).collect();
    let dls: Vec<String> = s.downloads.iter().filter(|d| d.profile_id == s.active_profile_id).map(|d| format!("{{\"id\":{},\"filename\":{},\"url\":{},\"status\":{},\"progress_pct\":{}}}", json::escape(&d.id), json::escape(&d.filename), json::escape(&d.url), json::escape(&d.status), d.progress_pct)).collect();
    let tasks: Vec<String> = s.tasks.iter().filter(|t| t.profile_id == s.active_profile_id).map(|t| {
        let subs: Vec<String> = t.subtasks.iter().map(|x| json::escape(x)).collect();
        format!("{{\"id\":{},\"title\":{},\"list\":{},\"priority\":{},\"due\":{},\"done\":{},\"subtasks\":[{}],\"source_url\":{}}}", json::escape(&t.id), json::escape(&t.title), json::escape(&t.list), json::escape(&t.priority), json::escape(&t.due), t.done, subs.join(","), json::escape(&t.source_url))
    }).collect();
    let notes: Vec<String> = s.notes.iter().filter(|n| n.profile_id == s.active_profile_id).map(|n| format!("{{\"id\":{},\"title\":{},\"content\":{}}}", json::escape(&n.id), json::escape(&n.title), json::escape(&n.content))).collect();
    let time_entries: Vec<String> = s.time_by_domain.iter().map(|(d, sec)| format!("{{\"domain\":{},\"seconds\":{}}}", json::escape(d), sec)).collect();
    let exts: Vec<String> = s.extensions.iter().map(|e| format!("{{\"id\":{},\"name\":{},\"version\":{},\"enabled\":{},\"description\":{}}}", json::escape(&e.id), json::escape(&e.name), json::escape(&e.version), e.enabled, json::escape(&e.description))).collect();
    let w_steps: Vec<String> = s.work.steps.iter().map(|st| format!("{{\"id\":{},\"title\":{},\"helper\":{},\"status\":{}}}", json::escape(&st.id), json::escape(&st.title), json::escape(&st.helper), json::escape(&st.status))).collect();
    let w_cards: Vec<String> = s.work.cards.iter().map(|c| format!("{{\"id\":{},\"kind\":{},\"title\":{},\"body\":{}}}", json::escape(&c.id), json::escape(&c.kind), json::escape(&c.title), json::escape(&c.body))).collect();
    let minis: Vec<String> = s.mini_windows.iter().map(|m| format!("{{\"id\":{},\"title\":{},\"url\":{}}}", json::escape(&m.id), json::escape(&m.title), json::escape(&m.url))).collect();
    let asks: Vec<String> = s.ask_messages.iter().map(|(r, c)| format!("{{\"role\":{},\"content\":{}}}", json::escape(r), json::escape(c))).collect();
    let sets: Vec<String> = s.settings.iter().map(|(k, v)| format!("{}:{}", json::escape(k), json::escape(v))).collect();
    let vault: Vec<String> = crate::vault::vault_load().iter().map(|e| format!("{{\"name\":{},\"username\":{}}}", json::escape(&e.name), json::escape(&e.username))).collect();

    format!(
        "{{\"mode\":{},\"sidebar_mode\":{},\"sidebar_width\":{},\"active_surface\":{},\"tool_slot\":{},\"active_profile_id\":{},\"active_space_id\":{},\"active_tab_id\":{},\"split_tab_id\":{},\"find_query\":{},\"launcher_open\":{},\"is_private\":{},\"total_blocked\":{},\"focus\":{{\"active\":{},\"duration_mins\":{},\"remaining_secs\":{}}},\"profiles\":[{}],\"spaces\":[{}],\"tabs\":[{}],\"closed_tabs\":[{}],\"kept_sites\":[{}],\"bookmarks\":[{}],\"history\":[{}],\"downloads\":[{}],\"tasks\":[{}],\"notes\":[{}],\"time_entries\":[{}],\"extensions\":[{}],\"work\":{{\"objective\":{},\"status\":{},\"pending_approval\":{},\"steps\":[{}],\"cards\":[{}]}},\"mini_windows\":[{}],\"ask_messages\":[{}],\"settings\":{{{}}},\"vault_entries\":[{}],\"settings_section\":{},\"status_notice\":{},\"engine_label\":{}}}",
        json::escape(mode), json::escape(sb_mode), s.sidebar_width, json::escape(surface), json::escape(tool),
        json::escape(&s.active_profile_id), json::escape(&s.active_space_id), json::escape(&s.active_tab_id),
        s.split_tab_id.as_deref().map(json::escape).unwrap_or_else(|| "null".into()),
        json::escape(&s.find_query), s.launcher_open, s.is_private(), s.total_blocked,
        s.focus.active, s.focus.duration_mins, s.focus.remaining_secs,
        profs.join(","), spaces.join(","), tabs.join(","), closed_tabs.join(","), kept.join(","), bms.join(","), hist.join(","), dls.join(","),
        tasks.join(","), notes.join(","), time_entries.join(","), exts.join(","),
        json::escape(&s.work.objective), json::escape(&s.work.status),
        s.work.pending_approval.as_deref().map(json::escape).unwrap_or_else(|| "null".into()),
        w_steps.join(","), w_cards.join(","), minis.join(","), asks.join(","), sets.join(","), vault.join(","), json::escape(&s.settings_section), json::escape(&s.status_notice), json::escape(if cfg!(target_os = "windows") { "WebView2" } else { "WebKitGTK Native" })
    )
}
