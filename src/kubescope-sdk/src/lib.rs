//! The API that Kubescope Next and its extensions are written against, ported
//! from the Python `kubescope.sdk`.
//!
//! It depends on nothing of the app, so it can be published on its own. The API is
//! unstable while [`API_VERSION`] is below 1.

pub mod context;
pub mod contributions;
pub mod errors;
pub mod events;
pub mod models;
pub mod quantity;

/// The version of the extension API; unstable until it is 1.
pub const API_VERSION: &str = "0";

/// What an extension may ask for in its manifest.
pub const PERMISSIONS: [&str; 12] = [
    "cluster.read",
    "cluster.write",
    "aws.read",
    "forward",
    "subprocess",
    "ui.dock",
    "ui.tab",
    "ui.page",
    "ui.settings",
    "ui.theme",
    "ui.window",
    "cli",
];
