use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ConnectionProfileId(pub String);

impl ConnectionProfileId {
    pub fn new() -> Self {
        Self(Uuid::new_v4().to_string())
    }
}

impl Default for ConnectionProfileId {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConnectionBackendKind {
    Mock,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConnectionProfile {
    pub id: ConnectionProfileId,
    pub display_name: String,
    pub host: String,
    pub port: u16,
    pub username: Option<String>,
    pub domain: Option<String>,
    pub backend: ConnectionBackendKind,
}

impl ConnectionProfile {
    pub fn new_mock(display_name: impl Into<String>, host: impl Into<String>) -> Self {
        Self {
            id: ConnectionProfileId::new(),
            display_name: display_name.into(),
            host: host.into(),
            port: 3389,
            username: None,
            domain: None,
            backend: ConnectionBackendKind::Mock,
        }
    }
}
