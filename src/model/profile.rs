#[derive(Clone, Debug)]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub is_private: bool,
    pub theme: String,
    pub blocker_enabled: bool,
    pub onboarding_done: bool,
}

#[derive(Clone, Debug)]
pub struct Space {
    pub id: String,
    pub profile_id: String,
    pub name: String,
}
