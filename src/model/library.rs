#[derive(Clone, Debug)]
pub struct KeptSite {
    pub id: String,
    pub profile_id: String,
    pub title: String,
    pub url: String,
}

#[derive(Clone, Debug)]
pub struct BookmarkItem {
    pub id: String,
    pub profile_id: String,
    pub title: String,
    pub url: String,
}

#[derive(Clone, Debug)]
pub struct HistoryItem {
    pub id: String,
    pub profile_id: String,
    pub title: String,
    pub url: String,
    pub visited_at: u64,
}

#[derive(Clone, Debug)]
pub struct DownloadItem {
    pub id: String,
    pub profile_id: String,
    pub filename: String,
    pub url: String,
    pub status: String,
    pub progress_pct: u8,
}

#[derive(Clone, Debug)]
pub struct ExtensionItem {
    pub id: String,
    pub name: String,
    pub version: String,
    pub enabled: bool,
    pub description: String,
}
