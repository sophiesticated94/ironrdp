use serde::Serialize;
use tauri::State;

use crate::app_state::AppState;

use super::CommandResult;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PluginListItem {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub load_error: Option<String>,
}

#[tauri::command]
pub async fn list_plugins(state: State<'_, AppState>) -> CommandResult<Vec<PluginListItem>> {
    list_plugins_from_state(&state).await
}

pub async fn list_plugins_from_state(_state: &AppState) -> CommandResult<Vec<PluginListItem>> {
    Ok(Vec::new())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn list_plugins_returns_empty_placeholder_list() {
        let state = AppState::default();

        assert_eq!(list_plugins_from_state(&state).await.unwrap(), Vec::new());
    }
}
