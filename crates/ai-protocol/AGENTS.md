# AI protocol crate

This crate owns the transport-neutral provider request, response and failure contract.

- Do not import Tauri, journal-core, Keychain, files or concrete HTTP clients.
- `Request` must continue to wipe API keys and request bodies through `Zeroizing`.
- Concrete hosts, provider JSON and HTTPS behavior stay in the desktop AI adapter.
- Validate with `cargo test -p ai-protocol --locked`.
