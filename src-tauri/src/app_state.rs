use std::{collections::HashMap, sync::Arc};

use tokio::sync::Mutex;

use crate::core::{ConnectionProfile, ConnectionProfileId, MockRdpBackend, SessionManager};
use crate::plugins::PluginRegistry;

pub type ConnectionProfiles = Arc<Mutex<HashMap<ConnectionProfileId, ConnectionProfile>>>;

pub struct AppState {
    pub connection_profiles: ConnectionProfiles,
    pub session_manager: SessionManager<MockRdpBackend>,
    pub plugin_registry: PluginRegistry,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            connection_profiles: Arc::new(Mutex::new(HashMap::new())),
            session_manager: SessionManager::new(MockRdpBackend::default()),
            plugin_registry: PluginRegistry,
        }
    }
}
