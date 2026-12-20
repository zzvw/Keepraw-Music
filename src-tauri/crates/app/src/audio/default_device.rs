//! Follow the OS default output device while nothing is pinned (#627),
//! and bring a pinned device back once it returns (#1165).
//!
//! With no device pinned, the output opens whatever the system default
//! is *at that moment* and the stream stays bound to that endpoint for
//! its lifetime (cpal 0.18 can follow the default by itself, but
//! `output::default_output_endpoint` opens the fixed endpoint instead).
//! Nothing used to subscribe to default-device changes — neither
//! Keepraw Music nor cpal 0.17, which exposed no notification API at all — so
//! plugging in a headset moved the system's default and left
//! playback on the old speakers. After #612 the picker at least told
//! the truth about which endpoint that was; "follow the OS default"
//! still followed nothing.
//!
//! The second kind of event is for a pinned device. Every open path
//! falls back to the default when the pin is no longer enumerated, and
//! keeps the pin as the request; a Bluetooth headset that drops and
//! reconnects is the usual case, and it is not always made the default
//! again — nor listed yet when it is. So an endpoint arriving is reported
//! too, and the engine reopens the pin if it is listed and not the device
//! playing. With nothing pinned, an arrival is ignored: it moves no
//! default.
//!
//! The listener hands the event to
//! [`super::output::schedule_default_device_follow`], which puts it
//! through the same rebuild gate the device-loss recovery uses: one
//! physical change can fire several notifications, and our own reopen
//! makes the outgoing stream fail, which schedules yet another rebuild.
//! The gate is what keeps that from becoming a cascade.
//!
//! The registration lasts for the life of the process. Nothing here is
//! ever unregistered: there is no point in the app's life where we stop
//! caring which device the system prefers, and a shutdown that tore the
//! listener down would still race the notification already in flight.

use tauri::AppHandle;

/// Subscribe to OS default-output changes. Called once from `setup`,
/// after the engine is registered in Tauri state — a notification that
/// lands before then simply finds no engine and returns.
///
/// Never fails the caller: a platform that refuses the subscription
/// logs and leaves the app exactly as it was before this existed.
pub fn spawn(app: AppHandle) {
    #[cfg(target_os = "windows")]
    windows_impl::spawn(app);
}

#[cfg(target_os = "windows")]
mod windows_impl {
    use tauri::AppHandle;
    use windows::core::{implement, Result as WinResult, PCWSTR};
    use windows::Win32::Foundation::PROPERTYKEY;
    use windows::Win32::Media::Audio::{
        eConsole, eRender, EDataFlow, ERole, IMMDeviceEnumerator, IMMNotificationClient,
        IMMNotificationClient_Impl, MMDeviceEnumerator, DEVICE_STATE, DEVICE_STATE_ACTIVE,
    };
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED,
    };

    use crate::audio::engine::OutputEvent;

    /// The COM sink. Holds the `AppHandle` so a notification can reach
    /// the engine without a global.
    #[implement(IMMNotificationClient)]
    struct DefaultDeviceWatcher {
        app: AppHandle,
    }

    impl IMMNotificationClient_Impl for DefaultDeviceWatcher_Impl {
        /// The default moved.
        ///
        /// Windows fires this once **per role** — console, multimedia,
        /// communications — for a single physical change. We keep only
        /// `eConsole` because that is the role both of our open paths
        /// ask for: cpal's `default_output_device` calls
        /// `GetDefaultAudioEndpoint(flow, eConsole)`, and so does
        /// `wasapi::get_default_device` on the exclusive side. Reacting
        /// to the other two roles would rebuild for a default we would
        /// never have opened.
        fn OnDefaultDeviceChanged(
            &self,
            flow: EDataFlow,
            role: ERole,
            _device_id: &PCWSTR,
        ) -> WinResult<()> {
            if flow == eRender && role == eConsole {
                tracing::debug!("default render endpoint changed (console role)");
                crate::audio::output::schedule_default_device_follow(
                    &self.app,
                    OutputEvent::DefaultChanged,
                );
            }
            Ok(())
        }

        /// An endpoint became usable — what a Bluetooth headset that
        /// reconnects sends, its endpoints going back to `ACTIVE`
        /// (#1165). Not filtered to render endpoints: telling them apart
        /// needs a COM call on the notification thread, and the engine
        /// already ignores an arrival unless a pinned device is listed
        /// and not the one playing, which a capture endpoint never is.
        fn OnDeviceStateChanged(&self, _device_id: &PCWSTR, state: DEVICE_STATE) -> WinResult<()> {
            if state == DEVICE_STATE_ACTIVE {
                tracing::debug!("an audio endpoint became active");
                crate::audio::output::schedule_default_device_follow(
                    &self.app,
                    OutputEvent::EndpointArrived,
                );
            }
            Ok(())
        }

        /// A new endpoint, for the same reason as the state change above.
        fn OnDeviceAdded(&self, _device_id: &PCWSTR) -> WinResult<()> {
            tracing::debug!("an audio endpoint was added");
            crate::audio::output::schedule_default_device_follow(
                &self.app,
                OutputEvent::EndpointArrived,
            );
            Ok(())
        }

        // The rest of the interface. A device disappearing does not move
        // the default on its own — Windows sends `OnDefaultDeviceChanged`
        // when it does — and losing the device we are playing on already
        // arrives as a cpal `DeviceNotAvailable`, which owns its own
        // recovery (#175).
        fn OnDeviceRemoved(&self, _device_id: &PCWSTR) -> WinResult<()> {
            Ok(())
        }

        fn OnPropertyValueChanged(&self, _device_id: &PCWSTR, _key: &PROPERTYKEY) -> WinResult<()> {
            Ok(())
        }
    }

    /// Register the sink on a thread of its own, and keep that thread
    /// alive for the life of the process.
    ///
    /// The thread is not an implementation detail: the enumerator and
    /// the sink have to stay referenced for the subscription to keep
    /// existing, and the apartment they were created in has to outlive
    /// them. A dedicated thread gives both without borrowing the main
    /// thread's apartment, which Tauri owns — the notifications arrive
    /// on COM's own threads, so the sink must live in a multithreaded
    /// apartment.
    pub(super) fn spawn(app: AppHandle) {
        let spawned = std::thread::Builder::new()
            .name("wf-default-device".into())
            .spawn(move || {
                // SAFETY: called once, on a thread this closure owns and
                // which never initializes COM again.
                let hr = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
                if hr.is_err() {
                    tracing::warn!(
                        ?hr,
                        "default-device watcher: COM init failed; not following the OS default"
                    );
                    return;
                }

                // SAFETY: the CLSID and the requested interface match,
                // and COM is initialized on this thread just above.
                let enumerator: IMMDeviceEnumerator =
                    match unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) } {
                        Ok(enumerator) => enumerator,
                        Err(err) => {
                            tracing::warn!(
                                %err,
                                "default-device watcher: no device enumerator; \
                                 not following the OS default"
                            );
                            return;
                        }
                    };

                let client: IMMNotificationClient = DefaultDeviceWatcher { app }.into();
                // SAFETY: `client` is a live COM object, held below for
                // as long as the subscription lasts.
                if let Err(err) =
                    unsafe { enumerator.RegisterEndpointNotificationCallback(&client) }
                {
                    tracing::warn!(
                        %err,
                        "default-device watcher: registration refused; \
                         not following the OS default"
                    );
                    return;
                }
                tracing::info!("following the OS default output device (WASAPI notifications)");

                // Hold both objects. Parking rather than returning is the
                // point: dropping them here would unregister the callback
                // we just installed.
                loop {
                    std::thread::park();
                }
            });
        if let Err(err) = spawned {
            tracing::warn!(%err, "default-device watcher: thread spawn failed");
        }
    }
}
