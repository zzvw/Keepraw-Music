//! Formats a file size for local image upload errors.

/// Bytes the way the interface spells them, so a refusal reads like
/// the sizes shown everywhere else in the app.
///
/// Mirrors `src/lib/format.ts`: binary steps, decimal labels, one
/// decimal below 100 and none above. Deliberately not localised — it
/// lands in an error string that already carries untranslated
/// technical detail, and a number the reader can compare against their
/// file manager is worth more than a translated unit.
pub(crate) fn human_bytes(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["KB", "MB", "GB", "TB"];
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let mut value = bytes as f64 / 1024.0;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if value < 100.0 {
        format!("{value:.1} {}", UNITS[unit])
    } else {
        format!("{value:.0} {}", UNITS[unit])
    }
}
