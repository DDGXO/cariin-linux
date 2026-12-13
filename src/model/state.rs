use std::collections::HashMap;

use super::library::{BookmarkItem, DownloadItem, ExtensionItem, HistoryItem, KeptSite};
use super::profile::{Profile, Space};
use super::tabs::{ClosedTab, TabItem};
use super::types::{ActiveSurface, AppMode, SidebarMode, ToolSlot};
use super::work::{NoteItem, TaskItem, WorkState};

#[derive(Clone, Debug)]
pub struct FocusState {
    pub active: bool,
    pub duration_mins: u64,
    pub remaining_secs: u64,
    pub blocked_domains: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct MiniWindow {
    pub id: String,
    pub title: String,
    pub url: String,
}

#[derive(Clone, Debug)]
pub struct AppState {
    pub mode: AppMode,
    pub sidebar_mode: SidebarMode,
    pub sidebar_width: u32,
    pub active_surface: ActiveSurface,
    pub tool_slot: ToolSlot,
    pub active_profile_id: String,
    pub active_space_id: String,
    pub active_tab_id: String,
    pub split_tab_id: Option<String>,
    pub find_query: String,
    pub launcher_open: bool,
    pub profiles: Vec<Profile>,
    pub spaces: Vec<Space>,
    pub tabs: Vec<TabItem>,
    pub closed_tabs: Vec<ClosedTab>,
    pub kept_sites: Vec<KeptSite>,
    pub bookmarks: Vec<BookmarkItem>,
    pub history: Vec<HistoryItem>,
    pub downloads: Vec<DownloadItem>,
    pub tasks: Vec<TaskItem>,
    pub notes: Vec<NoteItem>,
    pub time_by_domain: HashMap<String, u64>,
    pub focus: FocusState,
    pub paused_blocker_domains: Vec<String>,
    pub hidden_selectors: HashMap<String, Vec<String>>,
    pub total_blocked: u64,
    pub extensions: Vec<ExtensionItem>,
    pub work: WorkState,
    pub mini_windows: Vec<MiniWindow>,
    pub settings: HashMap<String, String>,
    pub ask_messages: Vec<(String, String)>,
    pub status_notice: String,
    pub settings_section: String,
    pub clipboard_text: String,
    pub clipboard_seq: u64,
    pub nav_seq: u64,
    pub reload_seq: u64,
    pub back_seq: u64,
    pub forward_seq: u64,
}

impl AppState {
    pub fn default_new() -> Self {
        let mut settings = HashMap::new();
        settings.insert("ui.theme".into(), "system".into());
        settings.insert("ui.newtab-wordmark".into(), "true".into());
        settings.insert("ui.newtab-trackers".into(), "true".into());
        settings.insert("ui.newtab-greeting".into(), "true".into());
        settings.insert("ui.newtab-clock".into(), "true".into());
        settings.insert("ui.newtab-tasks".into(), "true".into());
        settings.insert("ui.newtab-focus".into(), "true".into());
        settings.insert("search.engine".into(), "https://duckduckgo.com/?q=".into());
        settings.insert("ai.endpoint".into(), "".into());
        settings.insert("ai.model".into(), "gpt-4o-mini".into());
        settings.insert("ai.api_key".into(), "".into());
        settings.insert("privacy.blocker".into(), "true".into());
        settings.insert("agent.cursor".into(), "false".into());
        settings.insert("shortcuts.launcher".into(), "Ctrl+Shift+Space".into());

        Self {
            mode: AppMode::Browse,
            sidebar_mode: SidebarMode::Expanded,
            sidebar_width: 268,
            active_surface: ActiveSurface::Web,
            tool_slot: ToolSlot::None,
            active_profile_id: "default".into(),
            active_space_id: "space-1".into(),
            active_tab_id: "tab-1".into(),
            split_tab_id: None,
            find_query: String::new(),
            launcher_open: false,
            profiles: vec![Profile {
                id: "default".into(),
                name: "Personal".into(),
                is_private: false,
                theme: "system".into(),
                blocker_enabled: true,
                onboarding_done: true,
            }],
            spaces: vec![
                Space { id: "space-1".into(), profile_id: "default".into(), name: "General".into() },
                Space { id: "space-2".into(), profile_id: "default".into(), name: "Research".into() },
            ],
            tabs: vec![TabItem {
                id: "tab-1".into(),
                profile_id: "default".into(),
                space_id: "space-1".into(),
                title: "New Tab".into(),
                url: "cariin://newtab".into(),
                pinned: false,
                folder: String::new(),
                sleeping: false,
                blocked_count: 0,
                can_back: false,
                can_forward: false,
                agent: false,
            }],
            closed_tabs: vec![],
            kept_sites: vec![
                KeptSite { id: "kept-1".into(), profile_id: "default".into(), title: "Example".into(), url: "https://example.com".into() },
            ],
            bookmarks: vec![],
            history: vec![],
            downloads: vec![],
            tasks: vec![],
            notes: vec![],
            time_by_domain: HashMap::new(),
            focus: FocusState {
                active: false,
                duration_mins: 25,
                remaining_secs: 25 * 60,
                blocked_domains: vec!["reddit.com".into(), "x.com".into(), "youtube.com".into()],
            },
            paused_blocker_domains: vec![],
            hidden_selectors: HashMap::new(),
            total_blocked: 0,
            extensions: vec![
                ExtensionItem { id: "ext-darkreader".into(), name: "Dark Reader".into(), version: "4.9.92".into(), enabled: true, description: "Dark theme for websites".into() },
                ExtensionItem { id: "ext-bitwarden".into(), name: "Bitwarden".into(), version: "2026.1.0".into(), enabled: false, description: "Password manager".into() },
                ExtensionItem { id: "ext-vimium".into(), name: "Vimium".into(), version: "2.1.2".into(), enabled: false, description: "Keyboard navigation".into() },
            ],
            work: WorkState {
                objective: String::new(),
                status: "idle".into(),
                steps: vec![],
                cards: vec![],
                pending_approval: None,
            },
            mini_windows: vec![],
            settings,
            ask_messages: vec![],
            status_notice: String::new(),
            settings_section: "general".into(),
            clipboard_text: String::new(),
            clipboard_seq: 0,
            nav_seq: 0,
            reload_seq: 0,
            back_seq: 0,
            forward_seq: 0,
        }
    }

    pub fn active_profile(&self) -> Option<&Profile> {
        self.profiles.iter().find(|p| p.id == self.active_profile_id)
    }

    pub fn is_private(&self) -> bool {
        self.active_profile().is_some_and(|p| p.is_private)
    }

    pub fn active_tab(&self) -> Option<&TabItem> {
        self.tabs.iter().find(|t| t.id == self.active_tab_id)
    }

    pub fn agent_tab(&self) -> Option<&TabItem> {
        self.tabs
            .iter()
            .find(|t| t.agent && t.profile_id == self.active_profile_id)
    }
}
