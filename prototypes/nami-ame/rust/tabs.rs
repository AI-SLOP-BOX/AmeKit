//! Minimal tab & workspace state model for Nami.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tab {
    pub id: u64,
    pub title: String,
    pub url: String,
    pub workspace: String,
    pub pinned: bool,
    pub private: bool,
    pub muted: bool,
    pub archived: bool,
}

#[derive(Debug, Default)]
pub struct TabStore {
    next_id: u64,
    pub active_tab_id: Option<u64>,
    pub tabs: Vec<Tab>,
    pub recently_closed: Vec<Tab>,
}

impl TabStore {
    pub fn open(&mut self, title: impl Into<String>, url: impl Into<String>, workspace: impl Into<String>, private: bool) -> u64 {
        self.next_id += 1;
        let id = self.next_id;
        self.tabs.push(Tab {
            id,
            title: title.into(),
            url: url.into(),
            workspace: workspace.into(),
            pinned: false,
            private,
            muted: false,
            archived: false,
        });
        self.active_tab_id = Some(id);
        id
    }

    pub fn close(&mut self, id: u64) {
        if let Some(pos) = self.tabs.iter().position(|t| t.id == id) {
            let tab = self.tabs.remove(pos);
            if !tab.private {
                self.recently_closed.push(tab);
            }
            if self.active_tab_id == Some(id) {
                self.active_tab_id = self.tabs.last().map(|t| t.id);
            }
        }
    }

    pub fn restore_last_closed(&mut self) -> Option<u64> {
        let tab = self.recently_closed.pop()?;
        let id = tab.id;
        self.tabs.push(tab);
        self.active_tab_id = Some(id);
        Some(id)
    }

    pub fn archive(&mut self, id: u64) {
        if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id) {
            tab.archived = true;
        }
    }

    pub fn unarchive(&mut self, id: u64) {
        if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id) {
            tab.archived = false;
            self.active_tab_id = Some(id);
        }
    }

    pub fn active_in_workspace(&self, workspace: &str) -> Vec<&Tab> {
        self.tabs
            .iter()
            .filter(|t| !t.archived && t.workspace == workspace)
            .collect()
    }
}
