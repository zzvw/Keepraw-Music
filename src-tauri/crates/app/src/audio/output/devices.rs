//! Enumerating the output devices the Settings picker offers: using cpal.

use cpal::traits::{DeviceTrait, HostTrait};
use serde::Serialize;

use crate::error::{AppError, AppResult};

/// Description of one available output device, returned to the
/// frontend by [`list_output_devices`]. The `id` field is the cpal
/// device name — there is no stable platform-independent ID, so we
/// match by name when the user picks one.
#[derive(Debug, Clone, Serialize)]
pub struct OutputDeviceInfo {
    pub id: String,
    pub name: String,
    pub is_default: bool,
}

/// The name shown for a device, and on Windows the value
/// persisted in `profile_setting['audio.output_device']`.
///
/// On Windows that has to be `DEVPKEY_Device_FriendlyName`
/// (`"Speakers (Logitech PRO X Wireless Gaming Headset)"`), not
/// `DEVPKEY_Device_DeviceDesc`, the *generic* class name (literally
/// `"Speakers"`) shared by every endpoint of the same kind — three
/// speaker-class outputs would otherwise be three indistinguishable rows,
/// and a pin would not survive a restart. cpal 0.18 puts FriendlyName in
/// `description().name()`; 0.17 put DeviceDesc there and FriendlyName
/// first in `extended()`, which is why the first extended line wins.
pub(super) fn device_display_name(device: &cpal::Device) -> Option<String> {
    let desc = device.description().ok()?;
    if let Some(friendly) = desc.extended().next() {
        return Some(friendly.to_owned());
    }
    Some(desc.name().to_string())
}

/// The name a device is known by everywhere the app compares devices: the
/// persisted pin, the listing's `id`, the OS default and the device that
/// actually opened.
///
pub(super) fn device_key(device: &cpal::Device) -> Option<String> {
    device_display_name(device)
}

/// Enumerate every output device available on the default audio host.
/// The OS default is flagged so the UI can highlight it.
///
pub fn list_output_devices() -> AppResult<Vec<OutputDeviceInfo>> {
    let host = cpal::default_host();
    let default_name = host
        .default_output_device()
        .and_then(|d| device_display_name(&d));
    let devices = host
        .output_devices()
        .map_err(|e| AppError::Audio(format!("enumerate output devices: {e}")))?;
    let mut out = Vec::new();
    for device in devices {
        let Some(name) = device_display_name(&device) else {
            continue;
        };
        let is_default = default_name.as_deref().is_some_and(|n| n == name);
        out.push(OutputDeviceInfo {
            id: name.clone(),
            name,
            is_default,
        });
    }
    Ok(out)
}
