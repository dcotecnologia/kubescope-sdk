//! The API that Kubescope Next and its extensions are written against, ported
//! from the Python `kubescope.sdk`.
//!
//! It depends on nothing of the app, so it can be published on its own. The API is
//! unstable while [`API_VERSION`] is below 1.

pub mod ansi;
pub mod context;
pub mod contributions;
pub mod errors;
pub mod events;
pub mod models;
pub mod paths;
pub mod programs;
pub mod quantity;
pub mod redact;
pub mod testing;
pub mod ui;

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

/// What an extension library and the app must share to understand each other: the
/// version of this SDK and the compiler that built it. The extension exports it as
/// `KUBESCOPE_ABI` and the app refuses a library whose text differs.
pub const ABI: &str = concat!(
    "kubescope-sdk ",
    env!("CARGO_PKG_VERSION"),
    "; layout 3", // raise it whenever the traits or the structs an extension shares change
    "; ",
    env!("KUBESCOPE_RUSTC")
);

/// What an extension exports to be activated: it gets the [`context::Context`] and
/// says why it could not start with an error.
///
/// The context is shared (`Arc`), so that what the extension registers (a command, a
/// shortcut, a panel) can keep it and ask the app for what it needs when it runs. The
/// app takes back everything the extension registered before it lets its code go,
/// and with it the context the extension kept.
pub type Activate = fn(std::sync::Arc<dyn context::Context>) -> Result<(), String>;

/// Export the function an extension starts with, under the name its manifest gives
/// as `entry` (`library:name`), together with the ABI the app checks.
///
/// ```ignore
/// fn start(context: std::sync::Arc<dyn kubescope_sdk::context::Context>) -> Result<(), String> {
///     Ok(())
/// }
/// kubescope_sdk::export_extension!(activate, start);
/// ```
#[macro_export]
macro_rules! export_extension {
    ($name:ident, $start:path) => {
        #[unsafe(no_mangle)]
        pub static KUBESCOPE_ABI: &str = $crate::ABI;

        #[unsafe(no_mangle)]
        pub fn $name(
            context: ::std::sync::Arc<dyn $crate::context::Context>,
        ) -> Result<(), String> {
            $start(context)
        }
    };
}
