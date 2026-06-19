# RDP Engine

The RDP engine will sit behind a replaceable backend abstraction.

Planned backends:

- `MockRdpBackend` for UI, command, event, and plugin development.
- `IronRdpBackend` for the first real RDP integration spike.
- Future test/native backends if needed.

Phase 0 includes only a placeholder `MockRdpBackend`. It does not connect to RDP servers.
