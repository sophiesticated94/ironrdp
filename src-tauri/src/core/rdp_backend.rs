use async_trait::async_trait;
use thiserror::Error;

use super::{ConnectionProfile, InputEvent, SessionHandle, SessionId};

pub type RdpResult<T> = Result<T, RdpError>;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum RdpError {
    #[error("session not found: {0}")]
    SessionNotFound(SessionId),

    #[error("session {session_id} is in invalid state {state}")]
    InvalidSessionState {
        session_id: SessionId,
        state: String,
    },

    #[error("backend error: {0}")]
    Backend(String),
}

#[async_trait]
pub trait RdpBackend: Send + Sync {
    async fn connect(&self, profile: ConnectionProfile) -> RdpResult<SessionHandle>;

    async fn disconnect(&self, session_id: SessionId) -> RdpResult<()>;

    async fn send_input(&self, session_id: SessionId, input: InputEvent) -> RdpResult<()>;
}
