#[derive(Clone, Debug)]
pub struct TabItem {
    pub id: String,
    pub profile_id: String,
    pub space_id: String,
    pub title: String,
    pub url: String,
    pub pinned: bool,
    pub folder: String,
    pub sleeping: bool,
    pub blocked_count: u64,
    pub can_back: bool,
    pub can_forward: bool,
    // True for the single tab owned by the agent socket. Older
    // stored state has no such field and loads as false.
    pub agent: bool,
}

#[derive(Clone, Debug)]
pub struct ClosedTab {
    pub profile_id: String,
    pub space_id: String,
    pub title: String,
    pub url: String,
}
