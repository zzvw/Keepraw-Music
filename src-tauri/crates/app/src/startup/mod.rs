//! What `run` hands to the builder, kept out of the assembly itself: the
//! pre-flights that run before the builder exists, the `setup` hook,
//! and the window and run-event handlers.

#[cfg(test)]
mod csp_tests;
mod events;
mod fatal;
#[cfg(windows)]
mod legacy_import;
mod preflight;
pub(crate) mod resume_point;
mod setup;
#[cfg(windows)]
pub(crate) mod tray;
mod window;

pub(crate) use events::{on_run_event, on_second_instance, on_window_event};
pub(crate) use preflight::{preflight_render_mode, preflight_schema_guard};
pub(crate) use setup::setup;
