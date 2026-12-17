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

/// A request to the cluster or an AWS CLI command failed.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("{0}")]
pub struct ClusterError(pub String);

/// Why a call of the context failed: the extension did not ask for the
/// permission, the write mode is off, or the cluster (or a program) failed.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum AccessError {
    #[error(transparent)]
    PermissionDenied(#[from] PermissionDenied),
    #[error(transparent)]
    WriteModeOff(#[from] WriteModeOff),
    #[error(transparent)]
    Cluster(#[from] ClusterError),
}

/// What a call of the context answers.
pub type Access<T> = Result<T, AccessError>;
