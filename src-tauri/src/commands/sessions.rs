use serde::Deserialize;
use tauri::{AppHandle, Emitter, State};

use crate::{
    app_state::AppState,
    core::{
        ConnectionProfileId, InputEvent, SessionEvent, SessionHandle, SessionId, SessionSnapshot,
    },
    events::{
        SESSION_CLOSED, SESSION_CONNECTED, SESSION_CONNECTING, SESSION_CREATED, SESSION_ERROR,
    },
};

use super::{CommandError, CommandResult, SessionErrorEvent};

#[derive(Debug, Clone, Deserialize)]
pub struct ConnectSessionInput {
    pub profile_id: ConnectionProfileId,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SendSessionInput {
    pub session_id: SessionId,
    pub input: InputEvent,
}

#[tauri::command]
pub async fn connect_session(
    input: ConnectSessionInput,
    state: State<'_, AppState>,
    app: AppHandle,
) -> CommandResult<SessionHandle> {
    let result = connect_session_in_state(&state, input).await;

    match &result {
        Ok(handle) => emit_session_events(
            &app,
            &[
                SessionEvent::Created {
                    session_id: handle.session_id.clone(),
                },
                SessionEvent::Connecting {
                    session_id: handle.session_id.clone(),
                },
                SessionEvent::Connected {
                    session_id: handle.session_id.clone(),
                },
            ],
        ),
        Err(error) => emit_session_error(&app, None, error),
    }

    result
}

#[tauri::command]
pub async fn disconnect_session(
    session_id: SessionId,
    state: State<'_, AppState>,
    app: AppHandle,
) -> CommandResult<()> {
    let result = disconnect_session_in_state(&state, session_id.clone()).await;

    match &result {
        Ok(()) => emit_session_events(&app, &[SessionEvent::Closed { session_id }]),
        Err(error) => emit_session_error(&app, Some(session_id), error),
    }

    result
}

#[tauri::command]
pub async fn list_sessions(state: State<'_, AppState>) -> CommandResult<Vec<SessionSnapshot>> {
    list_sessions_from_state(&state).await
}

#[tauri::command]
pub async fn send_session_input(
    input: SendSessionInput,
    state: State<'_, AppState>,
) -> CommandResult<()> {
    send_session_input_in_state(&state, input).await
}

pub async fn connect_session_in_state(
    state: &AppState,
    input: ConnectSessionInput,
) -> CommandResult<SessionHandle> {
    let profile = state
        .connection_profiles
        .lock()
        .await
        .get(&input.profile_id)
        .cloned()
        .ok_or_else(|| CommandError::profile_not_found(&input.profile_id))?;

    Ok(state.session_manager.connect(profile).await?)
}

pub async fn disconnect_session_in_state(
    state: &AppState,
    session_id: SessionId,
) -> CommandResult<()> {
    Ok(state.session_manager.disconnect(session_id).await?)
}

pub async fn list_sessions_from_state(state: &AppState) -> CommandResult<Vec<SessionSnapshot>> {
    Ok(state.session_manager.list_sessions().await)
}

pub async fn send_session_input_in_state(
    state: &AppState,
    input: SendSessionInput,
) -> CommandResult<()> {
    Ok(state
        .session_manager
        .send_input(input.session_id, input.input)
        .await?)
}

fn emit_session_events(app: &AppHandle, events: &[SessionEvent]) {
    for event in events {
        let event_name = match event {
            SessionEvent::Created { .. } => SESSION_CREATED,
            SessionEvent::Connecting { .. } => SESSION_CONNECTING,
            SessionEvent::Connected { .. } => SESSION_CONNECTED,
            SessionEvent::Closed { .. } => SESSION_CLOSED,
            SessionEvent::Error { .. } => SESSION_ERROR,
            SessionEvent::Frame { .. } | SessionEvent::ClipboardText { .. } => continue,
        };

        let _ = app.emit(event_name, event);
    }
}

fn emit_session_error(app: &AppHandle, session_id: Option<SessionId>, error: &CommandError) {
    let _ = app.emit(
        SESSION_ERROR,
        SessionErrorEvent {
            session_id,
            message: error.sanitized_message().to_string(),
        },
    );
}

#[cfg(test)]
mod tests {
    use crate::{
        commands::connections::{create_connection_profile_in_state, ConnectionProfileInput},
        core::{ConnectionBackendKind, SessionState},
    };

    use super::*;

    fn profile_input() -> ConnectionProfileInput {
        ConnectionProfileInput {
            display_name: "Local".to_string(),
            host: "127.0.0.1".to_string(),
            port: 3389,
            username: None,
            domain: None,
            backend: ConnectionBackendKind::Mock,
        }
    }

    #[tokio::test]
    async fn connect_by_existing_profile_creates_connected_session() {
        let state = AppState::default();
        let profile = create_connection_profile_in_state(&state, profile_input())
            .await
            .unwrap();

        let handle = connect_session_in_state(
            &state,
            ConnectSessionInput {
                profile_id: profile.id.clone(),
            },
        )
        .await
        .unwrap();

        let sessions = list_sessions_from_state(&state).await.unwrap();
        assert_eq!(handle.profile_id, profile.id);
        assert_eq!(sessions.len(), 1);
        assert_eq!(sessions[0].state, SessionState::Connected);
    }

    #[tokio::test]
    async fn connect_by_missing_profile_returns_sanitized_error() {
        let state = AppState::default();

        let error = connect_session_in_state(
            &state,
            ConnectSessionInput {
                profile_id: ConnectionProfileId::new(),
            },
        )
        .await
        .unwrap_err();

        assert_eq!(error, CommandError::ConnectionProfileNotFound);
        assert_eq!(
            error.sanitized_message(),
            "connection profile was not found"
        );
    }

    #[tokio::test]
    async fn disconnect_existing_session_closes_it() {
        let state = AppState::default();
        let profile = create_connection_profile_in_state(&state, profile_input())
            .await
            .unwrap();
        let handle = connect_session_in_state(
            &state,
            ConnectSessionInput {
                profile_id: profile.id,
            },
        )
        .await
        .unwrap();

        disconnect_session_in_state(&state, handle.session_id)
            .await
            .unwrap();

        let sessions = list_sessions_from_state(&state).await.unwrap();
        assert_eq!(sessions[0].state, SessionState::Closed);
    }
}
