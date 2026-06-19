# rdp-forge

`rdp-forge` is an extensible Remote Desktop Protocol client scaffold built with Rust, Tauri v2, Svelte, and TypeScript.

The long-term goal is a clean RDP client architecture that can support multiple backends, community WebAssembly extensions, plugin permissions, session automation, overlays, macros, telemetry, and custom virtual-channel features.

## Stack

- Rust for the desktop backend and core engine.
- Tauri v2 for the desktop shell and frontend bridge.
- Svelte + TypeScript for the UI.
- SQLite for future local persistence.
- WebAssembly with Extism or Wasmtime for future plugin execution.
- IronRDP for the future real RDP backend.

## Current status

This repository is at Phase 0.

Implemented:

- Tauri v2 + Svelte + TypeScript scaffold.
- Rust module boundaries for commands, events, core, plugins, storage, and shared app state.
- Placeholder `MockRdpBackend`.
- Documentation stubs for the planned architecture.

Not implemented yet:

- Real RDP connections.
- Session lifecycle management.
- SQLite persistence.
- Plugin loading or execution.
- IronRDP integration.

## Development commands

Install dependencies:

```bash
pnpm install
```

Run the frontend type check:

```bash
pnpm check
```

Build the frontend:

```bash
pnpm build
```

Run the desktop app during development:

```bash
pnpm tauri dev
```

Run Rust checks from `src-tauri/`:

```bash
cargo fmt --check
cargo clippy
cargo test
```

## Architecture overview

The backend is organized into logical layers:

- `commands`: Tauri command entry points exposed to the frontend.
- `events`: canonical event names for backend-to-frontend communication.
- `core`: RDP/session domain and backend abstractions.
- `plugins`: future plugin manifest, registry, host, and runtime code.
- `storage`: future SQLite setup, migrations, and repositories.

The frontend should communicate with Rust only through typed Tauri command wrappers and events. UI components should not depend on Rust implementation details.

Real RDP support will be added later behind the same backend abstraction used by `MockRdpBackend`.
