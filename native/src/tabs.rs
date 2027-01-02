//! UI-thread-owned tab state for PNOIRA.
//!
//! This module deliberately contains no CEF handles. CEF callbacks bind a stable
//! application TabId to the browser's identifier after OnAfterCreated. Keeping
//! the state model independent makes lifecycle transitions testable without CEF.

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct TabId(u64);

impl TabId {
    pub fn get(self) -> u64 {
        self.0
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Tab {
    pub id: TabId,
    pub browser_id: Option<i32>,
    pub title: String,
    pub url: String,
    pub is_loading: bool,
    pub is_closing: bool,
}

impl Tab {
    fn pending(id: TabId, url: String) -> Self {
        Self {
            id,
            browser_id: None,
            title: "New Tab".to_owned(),
            url,
            is_loading: true,
            is_closing: false,
        }
    }
}

/// Ordered tab collection. Mutations are intended for CEF's browser-process UI
/// thread; callers must not hold a mutable borrow while invoking CEF APIs.
#[derive(Debug, Default)]
pub struct TabManager {
    tabs: Vec<Tab>,
    selected: Option<TabId>,
    next_id: u64,
}

impl TabManager {
    pub fn create_pending(&mut self, url: impl Into<String>) -> TabId {
        self.next_id += 1;
        let id = TabId(self.next_id);
        self.tabs.push(Tab::pending(id, url.into()));
        self.selected = Some(id);
        id
    }

    pub fn bind_browser(&mut self, tab_id: TabId, browser_id: i32) -> bool {
        let Some(tab) = self.tabs.iter_mut().find(|tab| tab.id == tab_id) else {
            return false;
        };
        if tab.is_closing {
            return false;
        }
        tab.browser_id = Some(browser_id);
        true
    }

    pub fn tab_for_browser(&self, browser_id: i32) -> Option<&Tab> {
        self.tabs.iter().find(|tab| tab.browser_id == Some(browser_id))
    }

    pub fn tab_for_browser_mut(&mut self, browser_id: i32) -> Option<&mut Tab> {
        self.tabs.iter_mut().find(|tab| tab.browser_id == Some(browser_id))
    }

    pub fn select(&mut self, tab_id: TabId) -> bool {
        if self.tabs.iter().any(|tab| tab.id == tab_id && !tab.is_closing) {
            self.selected = Some(tab_id);
            true
        } else {
            false
        }
    }

    pub fn selected(&self) -> Option<&Tab> {
        let id = self.selected?;
        self.tabs.iter().find(|tab| tab.id == id)
    }

    pub fn selected_mut(&mut self) -> Option<&mut Tab> {
        let id = self.selected?;
        self.tabs.iter_mut().find(|tab| tab.id == id)
    }

    pub fn mark_closing(&mut self, tab_id: TabId) -> bool {
        let Some(tab) = self.tabs.iter_mut().find(|tab| tab.id == tab_id) else {
            return false;
        };
        tab.is_closing = true;
        true
    }

    /// Remove a tab only after CEF's OnBeforeClose callback.
    /// If the selected tab closes, prefer the tab to its left, then the first
    /// remaining tab. Returns the newly selected ID, if any.
    pub fn remove_closed(&mut self, tab_id: TabId) -> Option<TabId> {
        let index = self.tabs.iter().position(|tab| tab.id == tab_id)?;
        let was_selected = self.selected == Some(tab_id);
        self.tabs.remove(index);
        if was_selected {
            self.selected = self
                .tabs
                .get(index.saturating_sub(1))
                .or_else(|| self.tabs.first())
                .map(|tab| tab.id);
        }
        self.selected
    }

    pub fn tabs(&self) -> &[Tab] {
        &self.tabs
    }

    pub fn len(&self) -> usize {
        self.tabs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.tabs.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::TabManager;

    #[test]
    fn creates_and_selects_tabs_in_order() {
        let mut tabs = TabManager::default();
        let first = tabs.create_pending("https://example.com");
        let second = tabs.create_pending("https://www.google.com");
        assert_eq!(tabs.len(), 2);
        assert_eq!(tabs.tabs()[0].id, first);
        assert_eq!(tabs.selected().map(|tab| tab.id), Some(second));
        assert!(tabs.select(first));
        assert_eq!(tabs.selected().map(|tab| tab.id), Some(first));
    }

    #[test]
    fn browser_identity_maps_callbacks_to_the_correct_tab() {
        let mut tabs = TabManager::default();
        let first = tabs.create_pending("https://one.example");
        let second = tabs.create_pending("https://two.example");
        assert!(tabs.bind_browser(first, 41));
        assert!(tabs.bind_browser(second, 42));
        assert_eq!(tabs.tab_for_browser(41).map(|tab| tab.id), Some(first));
        assert_eq!(tabs.tab_for_browser(42).map(|tab| tab.id), Some(second));
    }

    #[test]
    fn closing_removes_only_after_callback_and_selects_neighbor() {
        let mut tabs = TabManager::default();
        let first = tabs.create_pending("https://one.example");
        let second = tabs.create_pending("https://two.example");
        let third = tabs.create_pending("https://three.example");
        assert!(tabs.mark_closing(third));
        assert_eq!(tabs.len(), 3);
        assert_eq!(tabs.remove_closed(third), Some(second));
        assert_eq!(tabs.len(), 2);
        assert_eq!(tabs.selected().map(|tab| tab.id), Some(second));
        assert_eq!(tabs.remove_closed(first), Some(second));
    }

    #[test]
    fn unknown_or_closing_tabs_cannot_be_selected_or_bound() {
        let mut tabs = TabManager::default();
        let id = tabs.create_pending("about:blank");
        assert!(tabs.mark_closing(id));
        assert!(!tabs.select(id));
        assert!(!tabs.bind_browser(id, 7));
        assert_eq!(tabs.remove_closed(id), None);
        assert!(tabs.is_empty());
    }
}
