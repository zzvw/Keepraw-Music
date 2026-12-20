# Keepraw Music

This is a local-only desktop music player built with Tauri 2, React, TypeScript and Rust. Follow [AGENTS.md](AGENTS.md) and the [developer documentation](docs/README.md). Use Bun for frontend commands and Cargo for workspace checks.

- Keep the main window in a single WebView. UI changes must preserve system window controls and keyboard navigation.
- Keep playback position updates out of the global player context. Maintain the 4 Hz cap while playing; pause or stop timers when playback stops.
- Do not allocate, lock or log in the real-time audio callback. Keep filesystem work and audio analysis off that callback.
- Use typed frontend wrappers from `src/lib/tauri/`, and use a scoped profile pool for database operations.
- Do not edit applied SQL migrations. Keep user-facing errors translated in English and Simplified Chinese.
