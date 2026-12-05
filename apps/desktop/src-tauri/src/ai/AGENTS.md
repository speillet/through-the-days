# Native AI workflows

`Ai` remains the public provider/session authority. Application modules split connection, corrections, CBT and journal-analysis workflows without duplicating request state.

- Keep one `Requests` coordinator, generation, Keychain and provider transport per `Ai`.
- Never import Tauri commands or `AppState` lock/order policy from workflow modules.
- No workflow may retain prompts, answers or journal text outside its existing bounded operation.
- Preserve exact consent, evaluated-model gates, metadata-only request records and cancellation semantics.
- Focused check: `$HOME/.cargo/bin/cargo test -p through-the-days --lib --locked ai::`.
