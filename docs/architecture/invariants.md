# Architecture invariants

- Keep the real-time audio callback allocation-free, lock-free and log-free.
- Acquire the active profile and its pool once per operation. Do not reacquire a different pool mid-operation.
- Scan only readable roots and keep existing entries when a directory cannot be read.
- Translate user-facing errors in both `en` and `zh-CN`. Preserve saved settings and database migrations.
- Progress ticks do not update the global player context. Avoid polling window state or doing idle rendering work.
