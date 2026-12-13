use std::fs;
use std::path::PathBuf;

use crate::json::{self, JsonVal};
use crate::model::{
    AppState, BookmarkItem, DownloadItem, ExtensionItem, HistoryItem, KeptSite, NoteItem,
    Profile, Space, TabItem, TaskItem,
};

use super::persist::serialize_persistent;

pub fn data_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("CARIIN_DATA_DIR") {
        return PathBuf::from(dir);
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(&home).join(".local/share/cariin")
}

pub fn save_state(state: &AppState) -> Result<(), String> {
    let dir = data_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("create data dir: {e}"))?;

    let notes_root = dir.join("notes");
    for note in &state.notes {
        let is_priv = state
            .profiles
            .iter()
            .any(|p| p.id == note.profile_id && p.is_private);
        if is_priv {
            continue;
        }
        let pdir = notes_root.join(&note.profile_id);
        fs::create_dir_all(&pdir).map_err(|e| format!("create notes dir: {e}"))?;
        let path = pdir.join(format!("{}.md", note.id));
        let body = format!("# {}\n\n{}", note.title, note.content);
        fs::write(&path, body).map_err(|e| format!("write note: {e}"))?;
    }

    fs::write(dir.join("state.json"), serialize_persistent(state))
        .map_err(|e| format!("write state.json: {e}"))?;
    Ok(())
}

pub fn load_state() -> AppState {
    let mut state = AppState::default_new();
    let dir = data_dir();
    let Ok(raw) = fs::read_to_string(dir.join("state.json")) else {
        return state;
    };
    let Some(JsonVal::Obj(root)) = json::parse(&raw) else {
        return state;
    };

    if let Some(v) = root.get("active_profile_id").and_then(JsonVal::as_str) {
        state.active_profile_id = v.to_string();
    }
    if let Some(v) = root.get("active_space_id").and_then(JsonVal::as_str) {
        state.active_space_id = v.to_string();
    }
    if let Some(v) = root.get("active_tab_id").and_then(JsonVal::as_str) {
        state.active_tab_id = v.to_string();
    }
    if let Some(v) = root.get("total_blocked").and_then(JsonVal::as_u64) {
        state.total_blocked = v;
    }

    if let Some(arr) = root.get("profiles").and_then(JsonVal::as_arr) {
        let loaded: Vec<Profile> = arr
            .iter()
            .filter_map(|item| {
                let o = item.as_obj()?;
                Some(Profile {
                    id: o.get("id")?.as_str()?.to_string(),
                    name: o.get("name")?.as_str()?.to_string(),
                    is_private: o.get("is_private").and_then(JsonVal::as_bool).unwrap_or(false),
                    theme: o.get("theme").and_then(JsonVal::as_str).unwrap_or("system").to_string(),
                    blocker_enabled: o.get("blocker_enabled").and_then(JsonVal::as_bool).unwrap_or(true),
                    onboarding_done: o.get("onboarding_done").and_then(JsonVal::as_bool).unwrap_or(true),
                })
            })
            .collect();
        if !loaded.is_empty() {
            state.profiles = loaded;
        }
    }

    if let Some(arr) = root.get("spaces").and_then(JsonVal::as_arr) {
        let loaded: Vec<Space> = arr
            .iter()
            .filter_map(|item| {
                let o = item.as_obj()?;
                Some(Space {
                    id: o.get("id")?.as_str()?.to_string(),
                    profile_id: o.get("profile_id")?.as_str()?.to_string(),
                    name: o.get("name")?.as_str()?.to_string(),
                })
            })
            .collect();
        if !loaded.is_empty() {
            state.spaces = loaded;
        }
    }

    if let Some(arr) = root.get("tabs").and_then(JsonVal::as_arr) {
        let loaded: Vec<TabItem> = arr
            .iter()
            .filter_map(|item| {
                let o = item.as_obj()?;
                Some(TabItem {
                    id: o.get("id")?.as_str()?.to_string(),
                    profile_id: o.get("profile_id")?.as_str()?.to_string(),
                    space_id: o.get("space_id").and_then(JsonVal::as_str).unwrap_or("space-1").to_string(),
                    title: o.get("title")?.as_str()?.to_string(),
                    url: o.get("url")?.as_str()?.to_string(),
                    pinned: o.get("pinned").and_then(JsonVal::as_bool).unwrap_or(false),
                    folder: o.get("folder").and_then(JsonVal::as_str).unwrap_or("").to_string(),
                    sleeping: o.get("sleeping").and_then(JsonVal::as_bool).unwrap_or(false),
                    blocked_count: 0,
                    can_back: false,
                    can_forward: false,
                    agent: o.get("agent").and_then(JsonVal::as_bool).unwrap_or(false),
                })
            })
            .collect();
        if !loaded.is_empty() {
            state.tabs = loaded;
        }
    }

    if let Some(arr) = root.get("kept_sites").and_then(JsonVal::as_arr) {
        state.kept_sites = arr
            .iter()
            .filter_map(|item| {
                let o = item.as_obj()?;
                Some(KeptSite {
                    id: o.get("id")?.as_str()?.to_string(),
                    profile_id: o.get("profile_id")?.as_str()?.to_string(),
                    title: o.get("title")?.as_str()?.to_string(),
                    url: o.get("url")?.as_str()?.to_string(),
                })
            })
            .collect();
    }

    if let Some(arr) = root.get("bookmarks").and_then(JsonVal::as_arr) {
        state.bookmarks = arr
            .iter()
            .filter_map(|item| {
                let o = item.as_obj()?;
                Some(BookmarkItem {
                    id: o.get("id")?.as_str()?.to_string(),
                    profile_id: o.get("profile_id")?.as_str()?.to_string(),
                    title: o.get("title")?.as_str()?.to_string(),
                    url: o.get("url")?.as_str()?.to_string(),
                })
            })
            .collect();
    }

    if let Some(arr) = root.get("history").and_then(JsonVal::as_arr) {
        state.history = arr
            .iter()
            .filter_map(|item| {
                let o = item.as_obj()?;
                Some(HistoryItem {
                    id: o.get("id")?.as_str()?.to_string(),
                    profile_id: o.get("profile_id")?.as_str()?.to_string(),
                    title: o.get("title")?.as_str()?.to_string(),
                    url: o.get("url")?.as_str()?.to_string(),
                    visited_at: o.get("visited_at").and_then(JsonVal::as_u64).unwrap_or(0),
                })
            })
            .collect();
    }

    if let Some(arr) = root.get("downloads").and_then(JsonVal::as_arr) {
        state.downloads = arr
            .iter()
            .filter_map(|item| {
                let o = item.as_obj()?;
                Some(DownloadItem {
                    id: o.get("id")?.as_str()?.to_string(),
                    profile_id: o.get("profile_id")?.as_str()?.to_string(),
                    filename: o.get("filename")?.as_str()?.to_string(),
                    url: o.get("url")?.as_str()?.to_string(),
                    status: o.get("status").and_then(JsonVal::as_str).unwrap_or("completed").to_string(),
                    progress_pct: o.get("progress_pct").and_then(JsonVal::as_u64).unwrap_or(100) as u8,
                })
            })
            .collect();
    }

    if let Some(arr) = root.get("tasks").and_then(JsonVal::as_arr) {
        state.tasks = arr
            .iter()
            .filter_map(|item| {
                let o = item.as_obj()?;
                let subtasks = o
                    .get("subtasks")
                    .and_then(JsonVal::as_arr)
                    .map_or_default(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect());
                Some(TaskItem {
                    id: o.get("id")?.as_str()?.to_string(),
                    profile_id: o.get("profile_id")?.as_str()?.to_string(),
                    title: o.get("title")?.as_str()?.to_string(),
                    list: o.get("list").and_then(JsonVal::as_str).unwrap_or("today").to_string(),
                    priority: o.get("priority").and_then(JsonVal::as_str).unwrap_or("normal").to_string(),
                    due: o.get("due").and_then(JsonVal::as_str).unwrap_or("").to_string(),
                    done: o.get("done").and_then(JsonVal::as_bool).unwrap_or(false),
                    subtasks,
                    source_url: o.get("source_url").and_then(JsonVal::as_str).unwrap_or("").to_string(),
                })
            })
            .collect();
    }

    if let Some(obj) = root.get("settings").and_then(JsonVal::as_obj) {
        for (k, v) in obj {
            if let Some(s) = v.as_str() {
                state.settings.insert(k.clone(), s.to_string());
            }
        }
    }

    if let Some(arr) = root.get("extensions").and_then(JsonVal::as_arr) {
        let loaded: Vec<ExtensionItem> = arr
            .iter()
            .filter_map(|item| {
                let o = item.as_obj()?;
                Some(ExtensionItem {
                    id: o.get("id")?.as_str()?.to_string(),
                    name: o.get("name")?.as_str()?.to_string(),
                    version: o.get("version").and_then(JsonVal::as_str).unwrap_or("1.0").to_string(),
                    enabled: o.get("enabled").and_then(JsonVal::as_bool).unwrap_or(false),
                    description: o.get("description").and_then(JsonVal::as_str).unwrap_or("").to_string(),
                })
            })
            .collect();
        if !loaded.is_empty() {
            state.extensions = loaded;
        }
    }

    let notes_root = dir.join("notes");
    if let Ok(profiles_rd) = fs::read_dir(&notes_root) {
        for p_entry in profiles_rd.flatten() {
            let pid = p_entry.file_name().to_string_lossy().to_string();
            if let Ok(files_rd) = fs::read_dir(p_entry.path()) {
                for f_entry in files_rd.flatten() {
                    let path = f_entry.path();
                    if path.extension().and_then(|e| e.to_str()) == Some("md") {
                        if let Ok(raw_md) = fs::read_to_string(&path) {
                            let id = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "note".into());
                            let mut lines = raw_md.lines();
                            let first = lines.next().unwrap_or("Untitled");
                            let title = first.strip_prefix("# ").unwrap_or(first).to_string();
                            let rest: Vec<&str> = lines.collect();
                            let content = rest.join("\n").trim_start_matches('\n').to_string();
                            state.notes.push(NoteItem { id, profile_id: pid.clone(), title, content });
                        }
                    }
                }
            }
        }
    }

    state
}
