use serde::Deserialize;
use tauri::State;

use crate::{
    app_state::AppState,
    core::{ConnectionBackendKind, ConnectionProfile, ConnectionProfileId},
};

use super::{CommandError, CommandResult};

#[derive(Debug, Clone, Deserialize)]
pub struct ConnectionProfileInput {
    pub display_name: String,
    pub host: String,
    pub port: u16,
    pub username: Option<String>,
    pub domain: Option<String>,
    pub backend: ConnectionBackendKind,
}

impl ConnectionProfileInput {
    fn into_profile(self, id: ConnectionProfileId) -> ConnectionProfile {
        ConnectionProfile {
            id,
            display_name: self.display_name,
            host: self.host,
            port: self.port,
            username: self.username,
            domain: self.domain,
            backend: self.backend,
        }
    }
}

#[tauri::command]
pub async fn list_connection_profiles(
    state: State<'_, AppState>,
) -> CommandResult<Vec<ConnectionProfile>> {
    list_connection_profiles_from_state(&state).await
}

#[tauri::command]
pub async fn create_connection_profile(
    input: ConnectionProfileInput,
    state: State<'_, AppState>,
) -> CommandResult<ConnectionProfile> {
    create_connection_profile_in_state(&state, input).await
}

#[tauri::command]
pub async fn update_connection_profile(
    profile_id: ConnectionProfileId,
    input: ConnectionProfileInput,
    state: State<'_, AppState>,
) -> CommandResult<ConnectionProfile> {
    update_connection_profile_in_state(&state, profile_id, input).await
}

#[tauri::command]
pub async fn delete_connection_profile(
    profile_id: ConnectionProfileId,
    state: State<'_, AppState>,
) -> CommandResult<()> {
    delete_connection_profile_in_state(&state, profile_id).await
}

pub async fn list_connection_profiles_from_state(
    state: &AppState,
) -> CommandResult<Vec<ConnectionProfile>> {
    let mut profiles = state
        .connection_profiles
        .lock()
        .await
        .values()
        .cloned()
        .collect::<Vec<_>>();

    profiles.sort_by(|left, right| left.display_name.cmp(&right.display_name));

    Ok(profiles)
}

pub async fn create_connection_profile_in_state(
    state: &AppState,
    input: ConnectionProfileInput,
) -> CommandResult<ConnectionProfile> {
    let profile = input.into_profile(ConnectionProfileId::new());

    state
        .connection_profiles
        .lock()
        .await
        .insert(profile.id.clone(), profile.clone());

    Ok(profile)
}

pub async fn update_connection_profile_in_state(
    state: &AppState,
    profile_id: ConnectionProfileId,
    input: ConnectionProfileInput,
) -> CommandResult<ConnectionProfile> {
    let mut profiles = state.connection_profiles.lock().await;

    if !profiles.contains_key(&profile_id) {
        return Err(CommandError::profile_not_found(&profile_id));
    }

    let profile = input.into_profile(profile_id.clone());
    profiles.insert(profile_id, profile.clone());

    Ok(profile)
}

pub async fn delete_connection_profile_in_state(
    state: &AppState,
    profile_id: ConnectionProfileId,
) -> CommandResult<()> {
    let removed = state
        .connection_profiles
        .lock()
        .await
        .remove(&profile_id)
        .is_some();

    if removed {
        Ok(())
    } else {
        Err(CommandError::profile_not_found(&profile_id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(display_name: &str, host: &str) -> ConnectionProfileInput {
        ConnectionProfileInput {
            display_name: display_name.to_string(),
            host: host.to_string(),
            port: 3389,
            username: Some("user".to_string()),
            domain: None,
            backend: ConnectionBackendKind::Mock,
        }
    }

    #[tokio::test]
    async fn create_profile_then_list_includes_it() {
        let state = AppState::default();

        let profile = create_connection_profile_in_state(&state, input("Local", "127.0.0.1"))
            .await
            .unwrap();

        assert_eq!(
            list_connection_profiles_from_state(&state).await.unwrap(),
            vec![profile]
        );
    }

    #[tokio::test]
    async fn update_profile_changes_editable_fields() {
        let state = AppState::default();
        let profile = create_connection_profile_in_state(&state, input("Old", "old.example"))
            .await
            .unwrap();

        let updated = update_connection_profile_in_state(
            &state,
            profile.id.clone(),
            input("New", "new.example"),
        )
        .await
        .unwrap();

        assert_eq!(updated.id, profile.id);
        assert_eq!(updated.display_name, "New");
        assert_eq!(updated.host, "new.example");
    }

    #[tokio::test]
    async fn delete_profile_removes_it() {
        let state = AppState::default();
        let profile = create_connection_profile_in_state(&state, input("Local", "127.0.0.1"))
            .await
            .unwrap();

        delete_connection_profile_in_state(&state, profile.id)
            .await
            .unwrap();

        assert!(list_connection_profiles_from_state(&state)
            .await
            .unwrap()
            .is_empty());
    }
}
