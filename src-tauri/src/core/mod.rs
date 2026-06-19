pub mod connection_profile;
pub mod mock_backend;
pub mod rdp_backend;
pub mod session;
pub mod session_manager;

pub use connection_profile::{ConnectionBackendKind, ConnectionProfile, ConnectionProfileId};
pub use mock_backend::MockRdpBackend;
pub use rdp_backend::{RdpBackend, RdpError, RdpResult};
pub use session::{
    InputEvent, MouseButton, SessionEvent, SessionHandle, SessionId, SessionSnapshot, SessionState,
};
pub use session_manager::SessionManager;
