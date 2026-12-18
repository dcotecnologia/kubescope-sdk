//! What a page or a panel of an extension is, as plain data the app draws: the SDK never
//! depends on Qt. The `factory` of a page or a dock gives one of these, boxed, and the app
//! looks at what it is.

use std::sync::Arc;

/// A row of a table page: the key it reports when it is opened, and what its cells say.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableRow {
    pub key: String,
    pub cells: Vec<String>,
}

/// Reads the rows of a table page. The app calls it off the UI thread.
/// It is given the region the person chose (empty when the page has no regions).
pub type LoadRows = Arc<dyn Fn(&str) -> Result<Vec<TableRow>, String> + Send + Sync>;

/// Reads the text a row opens into, given its key. The app calls it off the UI thread.
/// It is given the key of the row and the region chosen.
pub type LoadDetails = Arc<dyn Fn(&str, &str) -> Result<String, String> + Send + Sync>;

/// Tells the region to start with, for the context in use.
pub type FirstRegion = Arc<dyn Fn() -> String + Send + Sync>;

/// Does what a right click on a row offers: the action, the key of the row and the region
/// chosen. It gives the title and the text the app opens in the viewer. The app calls it off
/// the UI thread.
pub type ActOnRow = Arc<dyn Fn(&str, &str, &str) -> Result<(String, String), String> + Send + Sync>;

/// An entry of the menu of a row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowAction {
    pub id: String,
    pub label: String,
}

/// A page that is a table: the app shows the columns, reads the rows when the page opens
/// (and again when the person refreshes it), and opens the details of a row.
#[derive(Clone)]
pub struct TablePage {
    pub columns: Vec<String>,
    /// The regions the person can choose from; none when the page does not use regions.
    pub regions: Vec<String>,
    pub first_region: Option<FirstRegion>,
    /// The widths of the columns, in pixels, for the first ones; the last one stretches.
    pub widths: Vec<u32>,
    pub load: LoadRows,
    pub details: Option<LoadDetails>,
    /// The entries of the right-click menu of a row, besides Details.
    pub actions: Vec<RowAction>,
    pub act: Option<ActOnRow>,
}

/// Answers a message of the person; the app calls it off the UI thread.
pub type Ask = Arc<dyn Fn(&str) -> Result<String, String> + Send + Sync>;

/// A panel to talk to an assistant: the person types, `ask` answers.
#[derive(Clone)]
pub struct ChatPanel {
    pub title: String,
    pub ask: Ask,
}

/// One notification of the bell, as plain data the app draws.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotificationItem {
    /// What the app gives back to `read` when the person reads it.
    pub key: String,
    pub title: String,
    pub message: String,
    /// The context and object it is about, as one line.
    pub about: String,
    /// "error", "warning" or "info"; the app colors the item by it.
    pub level: String,
    pub count: u64,
    /// When it happened, as the person reads it.
    pub when: String,
    pub unread: bool,
}

/// The bell of the top bar and its panel: the extension keeps the notifications, the app
/// draws them. Every function is called off the UI thread.
#[derive(Clone)]
pub struct NotificationsPanel {
    pub title: String,
    pub items: Arc<dyn Fn() -> Vec<NotificationItem> + Send + Sync>,
    /// The notifications not read yet, for the badge of the bell.
    pub unread: Arc<dyn Fn() -> usize + Send + Sync>,
    /// The person looked at everything.
    pub read_all: Arc<dyn Fn() + Send + Sync>,
    /// The person read one.
    pub read: Arc<dyn Fn(&str) + Send + Sync>,
    /// Forget every notification.
    pub clear: Arc<dyn Fn() + Send + Sync>,
}
