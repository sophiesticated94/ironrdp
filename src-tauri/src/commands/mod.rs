pub mod connections;
pub mod plugins;
pub mod sessions;

pub use connections::{
    create_connection_profile, delete_connection_profile, list_connection_profiles,
    update_connection_profile,
};
pub use plugins::list_plugins;
pub use sessions::{connect_session, disconnect_session, list_sessions, send_session_input};

use serde::Serialize;
use thiserror::Error;

use crate::core::{ConnectionProfileId, RdpError, SessionId};

#[tauri::command]
pub fn health_check() -> &'static str {
    "rdp-forge backend scaffold is ready"
}

pub type CommandResult<T> = Result<T, CommandError>;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Error)]
#[serde(tag = "type", content = "message", rename_all = "snake_case")]
pub enum CommandError {
    #[error("connection profile was not found")]
    ConnectionProfileNotFound,

    #[error("session was not found")]
    SessionNotFound,

    #[error("session is not in a valid state for this operation")]
    InvalidSessionState,

    #[error("backend operation failed")]
    BackendFailure,
}

impl CommandError {
    pub fn profile_not_found(_profile_id: &ConnectionProfileId) -> Self {
        Self::ConnectionProfileNotFound
    }

    pub fn from_rdp_error(error: RdpError) -> Self {
        match error {
            RdpError::SessionNotFound(_) => Self::SessionNotFound,
            RdpError::InvalidSessionState { .. } => Self::InvalidSessionState,
            RdpError::Backend(_) => Self::BackendFailure,
        }
    }

    pub fn sanitized_message(&self) -> &'static str {
        match self {
            Self::ConnectionProfileNotFound => "connection profile was not found",
            Self::SessionNotFound => "session was not found",
            Self::InvalidSessionState => "session is not in a valid state for this operation",
            Self::BackendFailure => "backend operation failed",
        }
    }
}

impl From<RdpError> for CommandError {
    fn from(error: RdpError) -> Self {
        Self::from_rdp_error(error)
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct SessionErrorEvent {
    pub session_id: Option<SessionId>,
    pub message: String,
}
