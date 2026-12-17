//! What goes wrong when an extension asks the app something.

use thiserror::Error;

/// The extension did not ask for the permission this needs.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("{0}")]
pub struct PermissionDenied(pub String);

/// The person has not turned on the write mode.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("the write mode is off")]
pub struct WriteModeOff;

/// The command does not exist, or is registered twice.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("{0}")]
pub struct CommandError(pub String);
