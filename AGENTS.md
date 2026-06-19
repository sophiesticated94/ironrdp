# AGENTS.md

## Project

Build an extensible Remote Desktop Protocol client using:

- Rust for the core engine.
- IronRDP as the RDP implementation foundation.
- Tauri v2 for the desktop shell.
- TypeScript + Svelte for the frontend.
- WebAssembly for community extensions.
- Wasmtime or Extism for the plugin runtime.
- SQLite for local profiles, settings, history, and plugin metadata.

The product name for now is `rdp-forge`.

The goal is not only to make a working RDP client, but to design a clean, extensible architecture that can later support community extensions, privileged core modules, session automation, clipboard filters, overlays, macros, telemetry, and custom virtual-channel features.

## Important Codex behavior

Do not stop after planning. Implement working code incrementally.

For each task:

1. Inspect the repository first.
2. Identify the smallest safe implementation step.
3. Modify files.
4. Run relevant formatters, linters, type checks, and tests.
5. Report exactly what changed, what works, and what remains incomplete.

Do not create fake implementations that pretend to connect to RDP. It is acceptable to use temporary mock/session backends, but they must be clearly named as mock implementations and isolated behind traits.

Do not hardcode secrets, credentials, hostnames, or test passwords.

Do not add large dependencies without explaining why.

Prefer small commits / small coherent changes.

## Architecture principles

Use layered architecture.

The Rust backend must not depend on frontend framework details.

The frontend must communicate with Rust through Tauri commands and events only.

The RDP engine must be behind traits so that we can swap:

- mock backend,
- IronRDP backend,
- future FreeRDP/native backend,
- test backend.

The plugin system must be capability-based. Plugins should not receive arbitrary access to the system. They receive only explicit host functions and event payloads.

The first plugin runtime should be simple and safe. Prefer WebAssembly modules loaded from a local `plugins/` directory with a manifest file.

## Repository structure

Target structure:

```text
rdp-forge/
  AGENTS.md
  README.md
  docs/
    architecture.md
    plugin-system.md
    rdp-engine.md
    tauri-frontend-bridge.md
    security-model.md
    roadmap.md

  src-tauri/
    Cargo.toml
    tauri.conf.json
    src/
      main.rs
      app_state.rs
      commands/
        mod.rs
        connections.rs
        sessions.rs
        plugins.rs
      events/
        mod.rs
        session_events.rs
      core/
        mod.rs
        connection_profile.rs
        session.rs
        session_manager.rs
        rdp_backend.rs
        mock_backend.rs
        ironrdp_backend.rs
      plugins/
        mod.rs
        manifest.rs
        host.rs
        runtime.rs
        permissions.rs
      storage/
        mod.rs
        db.rs
        migrations.rs
        repositories.rs

  src/
    app.html
    main.ts
    lib/
      api/
        tauri.ts
        connections.ts
        sessions.ts
        plugins.ts
      components/
        ConnectionList.svelte
        ConnectionEditor.svelte
        SessionTabs.svelte
        SessionView.svelte
        PluginManager.svelte
        StatusBar.svelte
      stores/
        connections.ts
        sessions.ts
        plugins.ts
      types/
        connection.ts
        session.ts
        plugin.ts
    routes or pages depending on chosen Svelte setup

  plugins/
    examples/
      session-logger/
        plugin.toml
        README.md
        src/
        Cargo.toml

  tests/
    fixtures/
```

If Tauri/Svelte scaffolding creates a slightly different structure, adapt it but keep the same logical boundaries.

## Rust quality rules

Use:

- `cargo fmt`
- `cargo clippy`
- `cargo test`

Use `anyhow` for application-level errors and `thiserror` for domain errors.

Use `serde` for command DTOs.

Use `tokio` for async work.

Use explicit domain types instead of passing raw strings everywhere.

Examples:

```rust
pub struct SessionId(pub String);
pub struct ConnectionProfileId(pub String);
```

Prefer traits for replaceable components:

```rust
#[async_trait::async_trait]
pub trait RdpBackend: Send + Sync {
    async fn connect(&self, profile: ConnectionProfile) -> Result<SessionHandle>;
    async fn disconnect(&self, session_id: SessionId) -> Result<()>;
    async fn send_input(&self, session_id: SessionId, input: InputEvent) -> Result<()>;
}
```

## Frontend quality rules

Use TypeScript.

Use Svelte stores for shared state.

Do not let UI components call raw Tauri commands directly everywhere. Wrap Tauri calls in `src/lib/api/*`.

Use typed DTOs matching Rust serde structures.

Use simple, clean UI first. No styling obsession before the architecture works.

## Tauri bridge rules

Expose Rust functionality through Tauri commands:

- `list_connection_profiles`
- `create_connection_profile`
- `update_connection_profile`
- `delete_connection_profile`
- `connect_session`
- `disconnect_session`
- `send_session_input`
- `list_plugins`
- `enable_plugin`
- `disable_plugin`
- `reload_plugins`

Use Tauri events for backend-to-frontend communication:

- `session://created`
- `session://connecting`
- `session://connected`
- `session://frame`
- `session://error`
- `session://closed`
- `plugin://loaded`
- `plugin://error`

Do not block the UI thread.

## RDP engine design

Start with `MockRdpBackend`.

Then add `IronRdpBackend`.

The `MockRdpBackend` should allow the UI, session manager, and plugin event system to be built before real RDP rendering is complete.

The `IronRdpBackend` should initially support the smallest real connection experiment possible. Do not try to implement all of RDP at once.

The core engine should emit normalized events:

```rust
pub enum SessionEvent {
    Created { session_id: SessionId },
    Connecting { session_id: SessionId },
    Connected { session_id: SessionId },
    Frame { session_id: SessionId, width: u32, height: u32, data: Vec<u8> },
    ClipboardText { session_id: SessionId, text: String },
    Error { session_id: SessionId, message: String },
    Closed { session_id: SessionId },
}
```

If actual frame data is not available yet, use a mock frame event only in the mock backend.

## Plugin system design

Use a manifest file per plugin:

```toml
id = "session-logger"
name = "Session Logger"
version = "0.1.0"
entry = "plugin.wasm"

[permissions]
session_events = true
clipboard_read = false
clipboard_write = false
network = false
filesystem = false
ui_overlay = false
```

The host must validate plugin manifests before loading.

Plugins receive JSON event payloads first. Later we can move to WIT/component model.

Initial plugin hooks:

- `on_session_event`
- `on_clipboard_text`
- `on_command`

Initial host functions:

- `log`
- `emit_notification`
- `request_command`

Do not allow plugins to execute arbitrary shell commands.

Do not give plugins direct filesystem/network access in MVP.

## Storage

Use SQLite.

Store:

- connection profiles,
- encrypted credential references, not raw passwords initially,
- session history,
- plugin registry,
- plugin enabled/disabled state,
- app settings.

For MVP, credentials can be omitted or provided at connection time. Do not store passwords until a proper OS keychain integration exists.

## Security model

Document security decisions in `docs/security-model.md`.

Minimum requirements:

- no raw password persistence in MVP,
- plugin capabilities explicit in manifest,
- plugin runtime isolated,
- plugin errors must not crash the app,
- RDP backend errors must not crash the UI,
- logs must not include passwords,
- connection profiles must redact sensitive fields when serialized to logs.

## Development order

Implement in this order:

### Phase 0 - scaffold

Create a Tauri v2 + Svelte + TypeScript app.

Add Rust module structure.

Add docs stubs.

Add formatting and linting scripts.

### Phase 1 - domain model

Implement:

- `ConnectionProfile`
- `SessionId`
- `SessionState`
- `SessionEvent`
- `RdpBackend` trait
- `MockRdpBackend`
- `SessionManager`

Add tests for session manager.

### Phase 2 - Tauri commands

Implement commands for:

- listing profiles,
- creating profile in memory,
- connecting via mock backend,
- disconnecting,
- listing sessions.

Emit session events to frontend.

### Phase 3 - frontend MVP

Implement UI:

- left sidebar with connection profiles,
- connection editor,
- connect button,
- session tabs,
- session view with mock display,
- status bar.

Use typed Tauri API wrappers.

### Phase 4 - SQLite persistence

Add SQLite.

Persist connection profiles and plugin enabled state.

Add migration setup.

### Phase 5 - plugin runtime MVP

Implement plugin manifest loader.

Implement plugin registry.

Load plugins from `plugins/`.

Create one example WASM plugin:

- receives session events,
- logs them through host function.

The plugin should not require real RDP yet.

### Phase 6 - IronRDP integration spike

Add `IronRdpBackend`.

Start with minimal connection code.

Keep it behind the `RdpBackend` trait.

Do not break the mock backend.

If IronRDP integration is complex, create `docs/ironrdp-integration-notes.md` explaining current blockers and next concrete steps.

### Phase 7 - rendering path

Design frame pipeline:

```text
IronRDP graphics/frame output
  -> Rust normalized frame event
  -> Tauri event/channel
  -> frontend canvas/WebGL/WebGPU renderer
```

Start with a simple canvas renderer.

Optimize later.

### Phase 8 - input path

Implement keyboard and mouse event capture in frontend.

Normalize input DTOs.

Send input to backend using Tauri command.

Mock backend should log input.

IronRDP backend should eventually translate input into RDP input events.

### Phase 9 - hardening

Add:

- redacted logging,
- error boundaries,
- plugin crash isolation,
- docs,
- basic tests,
- CI scripts if repository supports it.

## Definition of done for each phase

A phase is done only if:

- the app builds,
- Rust formatting passes,
- frontend type check passes,
- existing tests pass,
- docs are updated if architecture changed,
- incomplete parts are explicitly documented.

## Commands to prefer

Use the package manager already present. If none exists, prefer `pnpm`.

Expected commands after scaffold:

```bash
pnpm install
pnpm tauri dev
pnpm check
pnpm build

cd src-tauri
cargo fmt
cargo clippy
cargo test
```

If a command does not exist, add the appropriate script or document the correct command.

## Do not do yet

Do not implement full credential vault in MVP.

Do not implement marketplace yet.

Do not implement audio, drive redirection, printer redirection, smart cards, or multi-monitor before basic session lifecycle works.

Do not build custom RDP protocol from scratch before IronRDP spike.

Do not add native untrusted plugin loading.

Do not store passwords in SQLite.

## Expected first deliverable

The first complete deliverable should be:

- Tauri app opens.
- User can create a mock connection profile.
- User can click Connect.
- Session tab appears.
- Mock backend emits lifecycle events.
- Frontend displays session state.
- Plugin manager can list plugin manifests.
- One example WASM plugin logs session events.
- Documentation explains architecture and next steps.
