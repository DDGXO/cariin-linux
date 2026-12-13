use crate::json;
use crate::model::AppState;

pub(super) fn serialize_persistent(s: &AppState) -> String {
    let mut out = String::from("{\n");
    let priv_ids: Vec<&str> = s.profiles.iter().filter(|p| p.is_private).map(|p| p.id.as_str()).collect();
    let active_pid = if priv_ids.contains(&s.active_profile_id.as_str()) { "default" } else { s.active_profile_id.as_str() };

    out.push_str(&format!("  \"active_profile_id\": {},\n", json::escape(active_pid)));
    out.push_str(&format!("  \"active_space_id\": {},\n", json::escape(&s.active_space_id)));
    out.push_str(&format!("  \"active_tab_id\": {},\n", json::escape(&s.active_tab_id)));
    out.push_str(&format!("  \"total_blocked\": {},\n", s.total_blocked));

    let profs: Vec<String> = s.profiles.iter().filter(|p| !p.is_private).map(|p| {
        format!("{{\"id\":{},\"name\":{},\"is_private\":false,\"theme\":{},\"blocker_enabled\":{},\"onboarding_done\":{}}}",
            json::escape(&p.id), json::escape(&p.name), json::escape(&p.theme), p.blocker_enabled, p.onboarding_done)
    }).collect();
    out.push_str(&format!("  \"profiles\": [{}],\n", profs.join(",")));

    let spaces: Vec<String> = s.spaces.iter().filter(|sp| !priv_ids.contains(&sp.profile_id.as_str())).map(|sp| {
        format!("{{\"id\":{},\"profile_id\":{},\"name\":{}}}", json::escape(&sp.id), json::escape(&sp.profile_id), json::escape(&sp.name))
    }).collect();
    out.push_str(&format!("  \"spaces\": [{}],\n", spaces.join(",")));

    let tabs: Vec<String> = s.tabs.iter().filter(|t| !priv_ids.contains(&t.profile_id.as_str())).map(|t| {
        format!("{{\"id\":{},\"profile_id\":{},\"space_id\":{},\"title\":{},\"url\":{},\"pinned\":{},\"folder\":{},\"sleeping\":{},\"agent\":{}}}",
            json::escape(&t.id), json::escape(&t.profile_id), json::escape(&t.space_id), json::escape(&t.title), json::escape(&t.url), t.pinned, json::escape(&t.folder), t.sleeping, t.agent)
    }).collect();
    out.push_str(&format!("  \"tabs\": [{}],\n", tabs.join(",")));

    let kept: Vec<String> = s.kept_sites.iter().filter(|k| !priv_ids.contains(&k.profile_id.as_str())).map(|k| {
        format!("{{\"id\":{},\"profile_id\":{},\"title\":{},\"url\":{}}}", json::escape(&k.id), json::escape(&k.profile_id), json::escape(&k.title), json::escape(&k.url))
    }).collect();
    out.push_str(&format!("  \"kept_sites\": [{}],\n", kept.join(",")));

    let bms: Vec<String> = s.bookmarks.iter().filter(|b| !priv_ids.contains(&b.profile_id.as_str())).map(|b| {
        format!("{{\"id\":{},\"profile_id\":{},\"title\":{},\"url\":{}}}", json::escape(&b.id), json::escape(&b.profile_id), json::escape(&b.title), json::escape(&b.url))
    }).collect();
    out.push_str(&format!("  \"bookmarks\": [{}],\n", bms.join(",")));

    let hist: Vec<String> = s.history.iter().filter(|h| !priv_ids.contains(&h.profile_id.as_str())).map(|h| {
        format!("{{\"id\":{},\"profile_id\":{},\"title\":{},\"url\":{},\"visited_at\":{}}}", json::escape(&h.id), json::escape(&h.profile_id), json::escape(&h.title), json::escape(&h.url), h.visited_at)
    }).collect();
    out.push_str(&format!("  \"history\": [{}],\n", hist.join(",")));

    let dls: Vec<String> = s.downloads.iter().filter(|d| !priv_ids.contains(&d.profile_id.as_str())).map(|d| {
        format!("{{\"id\":{},\"profile_id\":{},\"filename\":{},\"url\":{},\"status\":{},\"progress_pct\":{}}}", json::escape(&d.id), json::escape(&d.profile_id), json::escape(&d.filename), json::escape(&d.url), json::escape(&d.status), d.progress_pct)
    }).collect();
    out.push_str(&format!("  \"downloads\": [{}],\n", dls.join(",")));

    let tasks: Vec<String> = s.tasks.iter().filter(|t| !priv_ids.contains(&t.profile_id.as_str())).map(|t| {
        let subs: Vec<String> = t.subtasks.iter().map(|x| json::escape(x)).collect();
        format!("{{\"id\":{},\"profile_id\":{},\"title\":{},\"list\":{},\"priority\":{},\"due\":{},\"done\":{},\"subtasks\":[{}],\"source_url\":{}}}",
            json::escape(&t.id), json::escape(&t.profile_id), json::escape(&t.title), json::escape(&t.list), json::escape(&t.priority), json::escape(&t.due), t.done, subs.join(","), json::escape(&t.source_url))
    }).collect();
    out.push_str(&format!("  \"tasks\": [{}],\n", tasks.join(",")));

    let exts: Vec<String> = s.extensions.iter().map(|e| {
        format!("{{\"id\":{},\"name\":{},\"version\":{},\"enabled\":{},\"description\":{}}}", json::escape(&e.id), json::escape(&e.name), json::escape(&e.version), e.enabled, json::escape(&e.description))
    }).collect();
    out.push_str(&format!("  \"extensions\": [{}],\n", exts.join(",")));

    let sets: Vec<String> = s.settings.iter().map(|(k, v)| format!("{}:{}", json::escape(k), json::escape(v))).collect();
    out.push_str(&format!("  \"settings\": {{{}}}\n}}", sets.join(",")));
    out
}
