//! What an extension can add to the app, as plain data. The window reads these
//! entries and builds the widgets; the `factory` of each is whatever builds it
//! (the SDK never depends on Qt). Every entry knows which extension put it
//! there, so removing an extension removes its entries.

use std::sync::Arc;

use serde_json::Value;

/// What builds a widget. The window gives it a parent and takes the widget as an
/// opaque handle; the Qt layer decides what that is.
pub type Factory = Arc<dyn Fn(&mut dyn std::any::Any) -> Box<dyn std::any::Any> + Send + Sync>;

/// What runs a command with the rest of the arguments and answers the exit code.
pub type Run = Arc<dyn Fn(&[String]) -> i32 + Send + Sync>;

/// A function with no arguments.
pub type Action = Arc<dyn Fn() + Send + Sync>;

/// A panel in the corner of the window, with a button that opens it.
#[derive(Clone)]
pub struct DockContribution {
    pub extension: String,
    pub key: String,
    pub factory: Factory,
    pub shortcut: String,
}

/// A page of the window, with its entry in the side menu: `title` in the menu
/// `group` of the `section`. `factory` builds its widget the first time it is
/// opened; `visible` says whether the entry shows.
#[derive(Clone)]
pub struct PageContribution {
    pub extension: String,
    pub section: String,
    pub group: String,
    pub title: String,
    pub factory: Factory,
    /// The page as plain data the app draws, when it is a table. It is typed, not boxed as
    /// `Any`: the type of a library is not the type of the app for `downcast`.
    pub table: Option<Arc<dyn Fn() -> crate::ui::TablePage + Send + Sync>>,
    pub subtitle: String,
    pub visible: Option<Arc<dyn Fn() -> bool + Send + Sync>>,
    /// The refresh button of the header.
    pub refresh: Option<Action>,
    /// The `set_pages` that made it; empty for an `add_page`.
    pub key: String,
}

/// A page an extension gives to `set_pages`: what `add_page` takes.
#[derive(Clone)]
pub struct PageSpec {
    pub section: String,
    pub group: String,
    pub title: String,
    pub factory: Factory,
    /// The page as plain data, when it is a table (see `PageContribution`).
    pub table: Option<Arc<dyn Fn() -> crate::ui::TablePage + Send + Sync>>,
    pub subtitle: String,
    pub visible: Option<Arc<dyn Fn() -> bool + Send + Sync>>,
    pub refresh: Option<Action>,
}

/// A kind of tab the window can open, besides its own.
#[derive(Clone)]
pub struct TabKind {
    pub extension: String,
    pub key: String,
    pub factory: Factory,
}

/// A color theme the extension offers, as the JSON document of a theme of the
/// app (`name`, `base`, `colors`, `opacity`); the app checks it.
#[derive(Debug, Clone, PartialEq)]
pub struct ThemeContribution {
    pub extension: String,
    pub id: String,
    pub document: Value,
}

/// A section of the Settings, built by the extension.
#[derive(Clone)]
pub struct SettingsSection {
    pub extension: String,
    pub title: String,
    pub factory: Factory,
}

/// A keyboard shortcut of the window that runs a function of the extension;
/// `default` is the key the person gets until they change it. With `application`
/// it works from every window of the app, not only the main one.
#[derive(Clone)]
pub struct ShortcutContribution {
    pub extension: String,
    pub action: String,
    pub label: String,
    pub default: String,
    pub handler: Action,
    pub application: bool,
}

/// A subcommand of the app, run with the rest of the arguments.
#[derive(Clone)]
pub struct CliCommand {
    pub extension: String,
    pub name: String,
    pub run: Run,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_command_runs_with_the_rest_of_the_arguments() {
        let command = CliCommand {
            extension: "acme.tools".into(),
            name: "count".into(),
            run: Arc::new(|args| i32::try_from(args.len()).unwrap()),
        };
        assert_eq!((command.run)(&["a".into(), "b".into()]), 2);
    }
}
