# Architecture

`rdp-forge` uses a layered architecture so the desktop UI, session engine, storage, and plugin runtime can evolve independently.

Planned flow:

```text
RDP backend -> normalized session events -> session manager -> plugins -> Tauri events -> UI
```

Phase 0 creates the project scaffold and Rust module boundaries only. Phase 1 will add domain types and the mock session engine.
