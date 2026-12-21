use std::path::Path;

use serde_json::Value;
use tauri::utils::config::parse::read_from;
use tauri::utils::platform::Target;

fn windows_config() -> Value {
    read_from(Target::Windows, Path::new(env!("CARGO_MANIFEST_DIR")))
        .expect("config parses")
        .0
}

fn directive<'a>(config: &'a Value, name: &str) -> Vec<&'a str> {
    config["app"]["security"]["csp"][name]
        .as_array()
        .unwrap_or_else(|| panic!("{name} is a list"))
        .iter()
        .map(|source| source.as_str().expect("a source is a string"))
        .collect()
}

#[test]
fn image_and_connection_sources_are_local() {
    let config = windows_config();
    assert_eq!(config["app"]["security"]["csp"]["media-src"], "'none'");
    assert_eq!(
        directive(&config, "connect-src"),
        ["ipc:", "http://ipc.localhost"]
    );
    assert_eq!(
        directive(&config, "img-src"),
        [
            "'self'",
            "asset:",
            "http://asset.localhost",
            "data:",
            "blob:"
        ]
    );
}

#[test]
fn desktop_starts_with_only_the_hidden_main_window() {
    let config = windows_config();
    let windows = config["app"]["windows"].as_array().unwrap();
    assert_eq!(windows.len(), 1);
    assert_eq!(windows[0]["label"], "main");
    assert_eq!(windows[0]["visible"], false);
}
