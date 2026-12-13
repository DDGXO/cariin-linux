#[derive(Clone, Debug)]
pub struct TaskItem {
    pub id: String,
    pub profile_id: String,
    pub title: String,
    pub list: String,
    pub priority: String,
    pub due: String,
    pub done: bool,
    pub subtasks: Vec<String>,
    pub source_url: String,
}

#[derive(Clone, Debug)]
pub struct NoteItem {
    pub id: String,
    pub profile_id: String,
    pub title: String,
    pub content: String,
}

#[derive(Clone, Debug)]
pub struct WorkStep {
    pub id: String,
    pub title: String,
    pub helper: String,
    pub status: String,
}

#[derive(Clone, Debug)]
pub struct WorkCard {
    pub id: String,
    pub kind: String,
    pub title: String,
    pub body: String,
}

#[derive(Clone, Debug)]
pub struct WorkState {
    pub objective: String,
    pub status: String,
    pub steps: Vec<WorkStep>,
    pub cards: Vec<WorkCard>,
    pub pending_approval: Option<String>,
}
