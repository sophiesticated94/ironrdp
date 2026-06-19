# Tauri Frontend Bridge

The frontend communicates with Rust through Tauri commands and events.

Planned command categories:

- connection profile management,
- session lifecycle,
- input forwarding,
- plugin registry management.

Planned event categories:

- session lifecycle events,
- frame events,
- plugin load/error events.

Phase 0 exposes only a minimal health-check command to keep the scaffold compile-safe.
