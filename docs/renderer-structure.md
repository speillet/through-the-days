# Renderer module structure

## Journal transport composition

The renderer separates framework-free contracts from React composition. `api/contracts.ts` describes the shared journal interface; `api/errors.ts` validates and normalizes command errors. Native and memory adapters import those leaf modules directly. `api/client.ts` owns React context and journal-change notifications, with compatibility exports for existing UI callers.

Both adapters satisfy the same structural interface without importing React or a concrete UI. Transitive import guards preserve that dependency direction. Existing public API tests retain their observable assertions and exercise native marshalling, error normalization and memory-journal behavior. Shared test setup installs browser shims only in DOM environments, permitting Node-environment architecture checks.

No provider, data format, persistence authority, command, prompt, schema or product behavior changes. Further separation of analysis lifecycle and rendering is tracked in the active refactor change.
