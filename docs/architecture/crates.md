# Cargo workspace

- `keepraw-music-core`: local library scanning, tag parsing, artwork sizing, audio decoding and playlist logic.
- `keepraw-music`: desktop application, Tauri IPC, audio output, system media controls, filesystem watching and profile management.

Core code does not depend on Tauri. The app owns SQLite profile connections and window state; the React UI calls it through typed IPC wrappers.
