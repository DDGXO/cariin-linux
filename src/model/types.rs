#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AppMode { Browse, Work }

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SidebarMode { Expanded, Compact, Hidden }

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ActiveSurface {
    Web, Settings, Library, History, Downloads, Tasks, Notes, Time, Extensions, Work, Onboarding,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ToolSlot { None, Ask, Notes }
