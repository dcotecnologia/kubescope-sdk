//! The events the app tells the extensions about. An extension subscribes with
//! `on` and gets the payload. The app never lets a handler that fails stop the
//! others.

use serde_json::{Map, Value};

pub const CONTEXT_CHANGED: &str = "context_changed";
pub const THEME_CHANGED: &str = "theme_changed";
pub const LANGUAGE_CHANGED: &str = "language_changed";
pub const WRITE_MODE_CHANGED: &str = "write_mode_changed";
pub const SHUTDOWN: &str = "shutdown";
/// The Settings page was opened or left: `shown: bool`.
pub const SETTINGS_SHOWN: &str = "settings_shown";
/// The app has something to tell the person: `level` ("error", "warning" or
/// "info"), `title`, `message`, `key` (the same key is the same notice), `repeat`,
/// `context`, and, for a notice of something done, `category` ("action", "pod"
/// or "task") and `system` (whether the system should be told).
pub const NOTIFICATION: &str = "notification";

pub const EVENTS: [&str; 7] = [
    CONTEXT_CHANGED,
    THEME_CHANGED,
    LANGUAGE_CHANGED,
    WRITE_MODE_CHANGED,
    SHUTDOWN,
    SETTINGS_SHOWN,
    NOTIFICATION,
];

/// What an event carries, by name.
pub type Payload = Map<String, Value>;

/// A handler an extension gives to `on`.
pub type Handler = Box<dyn Fn(&Payload) + Send + Sync>;

/// What the app offers to subscribe.
pub trait Events {
    /// Call `handler` on every `event`; returns the function that stops it.
    fn on(&self, event: &str, handler: Handler) -> Box<dyn FnOnce() + Send>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_event_is_listed_once() {
        let mut names = EVENTS.to_vec();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), 7);
        assert!(EVENTS.contains(&NOTIFICATION));
    }
}
