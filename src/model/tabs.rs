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
}

#[derive(Clone, Debug)]
pub struct ClosedTab {
    pub profile_id: String,
    pub space_id: String,
    pub title: String,
    pub url: String,
}
