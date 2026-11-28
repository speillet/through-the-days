---
status: accepted
date: 2026-11-29
---

# Use remote AI providers with the person's own key

The roadmap planned an optional local Ollama model first, with remote providers only later and with per-request consent. On 29 November 2026 the user chose remote providers with their own API key instead: Claude first, then OpenAI, then OpenRouter, each with a tested model chosen in Settings, and no local model (D-018). The first use is requested spelling, grammar and punctuation corrections (D-019), then CBT suggestions.

This trades AI that could run offline and keep text on the Mac for simpler setup and stronger models. Every AI request now sends text to the chosen provider and is billed to the person's key. The consequences are kept explicit: AI stays off without a saved key; the key lives only in macOS Keychain, never in the journal, backups, exports, logs or the renderer; each request names the provider and model and shows exactly what will be sent before the person consents to that request; only technical request metadata is kept. Writing, reading, backups and manual worksheets never depend on a provider. A future local adapter would be a new decision, not a hidden fallback.
