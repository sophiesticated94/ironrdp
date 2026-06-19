# Security Model

Security decisions are documented from the start because `rdp-forge` will eventually handle remote desktop credentials, session data, clipboard contents, and untrusted plugins.

Minimum security principles:

- Do not persist raw passwords in the MVP.
- Do not log secrets, tokens, credentials, or passwords.
- Keep plugin permissions explicit.
- Isolate plugin failures from the main app.
- Keep backend errors from crashing the UI.

Phase 0 does not store credentials and does not execute plugins.
