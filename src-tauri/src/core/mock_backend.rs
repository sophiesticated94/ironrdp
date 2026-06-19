use std::sync::Arc;

use tokio::sync::Mutex;

use super::{ConnectionProfile, InputEvent, RdpBackend, RdpResult, SessionHandle, SessionId};

#[derive(Debug, Default, Clone)]
pub struct MockRdpBackend {
    inputs: Arc<Mutex<Vec<(SessionId, InputEvent)>>>,
}

impl MockRdpBackend {
    pub fn name(&self) -> &'static str {
        "mock"
    }

    pub async fn recorded_inputs(&self) -> Vec<(SessionId, InputEvent)> {
        self.inputs.lock().await.clone()
    }
}

#[async_trait::async_trait]
impl RdpBackend for MockRdpBackend {
    async fn connect(&self, profile: ConnectionProfile) -> RdpResult<SessionHandle> {
        Ok(SessionHandle {
            session_id: SessionId::new(),
            profile_id: profile.id,
        })
    }

    async fn disconnect(&self, _session_id: SessionId) -> RdpResult<()> {
        Ok(())
    }

    async fn send_input(&self, session_id: SessionId, input: InputEvent) -> RdpResult<()> {
        self.inputs.lock().await.push((session_id, input));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::ConnectionProfile;

    #[tokio::test]
    async fn mock_backend_connect_returns_session_handle() {
        let backend = MockRdpBackend::default();
        let profile = ConnectionProfile::new_mock("Local test", "127.0.0.1");

        let handle = backend.connect(profile.clone()).await.unwrap();

        assert!(!handle.session_id.0.is_empty());
        assert_eq!(handle.profile_id, profile.id);
    }
}
