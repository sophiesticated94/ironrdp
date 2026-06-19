# Plugin System

The plugin system will be capability-based. Plugins must declare permissions in a manifest before the host loads them.

MVP direction:

- Load WebAssembly plugins from `plugins/`.
- Validate `plugin.toml` manifests.
- Send JSON event payloads to hooks such as `on_session_event`.
- Expose only explicit host functions such as `log` and `emit_notification`.

Plugins must not receive arbitrary shell, filesystem, or network access in the MVP.
