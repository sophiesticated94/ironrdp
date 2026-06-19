use std::{collections::HashMap, sync::Arc};

use tokio::sync::Mutex;

use super::{
    ConnectionProfile, InputEvent, RdpBackend, RdpError, RdpResult, SessionEvent, SessionHandle,
    SessionId, SessionSnapshot, SessionState,
};

#[derive(Debug, Clone)]
struct SessionRecord {
    handle: SessionHandle,
    state: SessionState,
    sequence: u64,
}

#[derive(Debug, Default)]
struct SessionManagerState {
    sessions: HashMap<SessionId, SessionRecord>,
    events: Vec<SessionEvent>,
    next_sequence: u64,
}

pub struct SessionManager<B>
where
    B: RdpBackend,
{
    backend: B,
    state: Arc<Mutex<SessionManagerState>>,
}

impl<B> SessionManager<B>
where
    B: RdpBackend,
{
    pub fn new(backend: B) -> Self {
        Self {
            backend,
            state: Arc::new(Mutex::new(SessionManagerState::default())),
        }
    }

    pub async fn connect(&self, profile: ConnectionProfile) -> RdpResult<SessionHandle> {
        let handle = self.backend.connect(profile).await?;

        let mut state = self.state.lock().await;
        let sequence = state.next_sequence;
        state.next_sequence += 1;

        state.sessions.insert(
            handle.session_id.clone(),
            SessionRecord {
                handle: handle.clone(),
                state: SessionState::Connected,
                sequence,
            },
        );

        Self::push_lifecycle_events(&mut state.events, &handle.session_id);

        Ok(handle)
    }

    pub async fn disconnect(&self, session_id: SessionId) -> RdpResult<()> {
        {
            let state = self.state.lock().await;
            let record = state
                .sessions
                .get(&session_id)
                .ok_or_else(|| RdpError::SessionNotFound(session_id.clone()))?;

            if record.state == SessionState::Closed {
                return Err(RdpError::InvalidSessionState {
                    session_id,
                    state: SessionState::Closed.to_string(),
                });
            }
        }

        self.backend.disconnect(session_id.clone()).await?;

        let mut state = self.state.lock().await;
        let record = state
            .sessions
            .get_mut(&session_id)
            .ok_or_else(|| RdpError::SessionNotFound(session_id.clone()))?;
        record.state = SessionState::Closed;
        state.events.push(SessionEvent::Closed { session_id });

        Ok(())
    }

    pub async fn send_input(&self, session_id: SessionId, input: InputEvent) -> RdpResult<()> {
        {
            let state = self.state.lock().await;
            let record = state
                .sessions
                .get(&session_id)
                .ok_or_else(|| RdpError::SessionNotFound(session_id.clone()))?;

            if record.state != SessionState::Connected {
                return Err(RdpError::InvalidSessionState {
                    session_id,
                    state: record.state.to_string(),
                });
            }
        }

        self.backend.send_input(session_id, input).await
    }

    pub async fn list_sessions(&self) -> Vec<SessionSnapshot> {
        let mut records = self
            .state
            .lock()
            .await
            .sessions
            .values()
            .cloned()
            .collect::<Vec<_>>();

        records.sort_by_key(|record| record.sequence);

        records
            .into_iter()
            .map(|record| {
                SessionSnapshot::new(
                    record.handle.session_id,
                    record.handle.profile_id,
                    record.state,
                )
            })
            .collect()
    }

    pub async fn events(&self) -> Vec<SessionEvent> {
        self.state.lock().await.events.clone()
    }

    fn push_lifecycle_events(events: &mut Vec<SessionEvent>, session_id: &SessionId) {
        events.push(SessionEvent::Created {
            session_id: session_id.clone(),
        });
        events.push(SessionEvent::Connecting {
            session_id: session_id.clone(),
        });
        events.push(SessionEvent::Connected {
            session_id: session_id.clone(),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{ConnectionProfile, MockRdpBackend, MouseButton};

    fn profile() -> ConnectionProfile {
        ConnectionProfile::new_mock("Test profile", "127.0.0.1")
    }

    #[tokio::test]
    async fn connect_stores_connected_session() {
        let manager = SessionManager::new(MockRdpBackend::default());

        let handle = manager.connect(profile()).await.unwrap();
        let sessions = manager.list_sessions().await;

        assert_eq!(sessions.len(), 1);
        assert_eq!(sessions[0].session_id, handle.session_id);
        assert_eq!(sessions[0].state, SessionState::Connected);
    }

    #[tokio::test]
    async fn connect_emits_ordered_lifecycle_events() {
        let manager = SessionManager::new(MockRdpBackend::default());

        let handle = manager.connect(profile()).await.unwrap();
        let events = manager.events().await;

        assert_eq!(
            events,
            vec![
                SessionEvent::Created {
                    session_id: handle.session_id.clone()
                },
                SessionEvent::Connecting {
                    session_id: handle.session_id.clone()
                },
                SessionEvent::Connected {
                    session_id: handle.session_id
                },
            ]
        );
    }

    #[tokio::test]
    async fn disconnect_closes_session_and_emits_event() {
        let manager = SessionManager::new(MockRdpBackend::default());
        let handle = manager.connect(profile()).await.unwrap();

        manager.disconnect(handle.session_id.clone()).await.unwrap();

        let sessions = manager.list_sessions().await;
        let events = manager.events().await;

        assert_eq!(sessions[0].state, SessionState::Closed);
        assert_eq!(
            events.last(),
            Some(&SessionEvent::Closed {
                session_id: handle.session_id
            })
        );
    }

    #[tokio::test]
    async fn disconnect_unknown_session_returns_error() {
        let manager = SessionManager::new(MockRdpBackend::default());
        let session_id = SessionId::new();

        let error = manager.disconnect(session_id.clone()).await.unwrap_err();

        assert_eq!(error, RdpError::SessionNotFound(session_id));
    }

    #[tokio::test]
    async fn send_input_to_connected_session_succeeds() {
        let backend = MockRdpBackend::default();
        let manager = SessionManager::new(backend.clone());
        let handle = manager.connect(profile()).await.unwrap();
        let input = InputEvent::MouseButton {
            button: MouseButton::Left,
            pressed: true,
        };

        manager
            .send_input(handle.session_id.clone(), input.clone())
            .await
            .unwrap();

        assert_eq!(
            backend.recorded_inputs().await,
            vec![(handle.session_id, input)]
        );
    }

    #[tokio::test]
    async fn send_input_to_unknown_session_returns_error() {
        let manager = SessionManager::new(MockRdpBackend::default());
        let session_id = SessionId::new();

        let error = manager
            .send_input(session_id.clone(), InputEvent::MouseMove { x: 12, y: 24 })
            .await
            .unwrap_err();

        assert_eq!(error, RdpError::SessionNotFound(session_id));
    }

    #[tokio::test]
    async fn send_input_to_closed_session_returns_error() {
        let manager = SessionManager::new(MockRdpBackend::default());
        let handle = manager.connect(profile()).await.unwrap();
        manager.disconnect(handle.session_id.clone()).await.unwrap();

        let error = manager
            .send_input(
                handle.session_id.clone(),
                InputEvent::MouseMove { x: 1, y: 2 },
            )
            .await
            .unwrap_err();

        assert_eq!(
            error,
            RdpError::InvalidSessionState {
                session_id: handle.session_id,
                state: SessionState::Closed.to_string()
            }
        );
    }
}
