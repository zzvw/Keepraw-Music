import { announceSettingWrite } from "../settingWrites";
import { invoke } from "./invoke";

export function getNotificationsTrackChange(): Promise<boolean> {
  return invoke<boolean>("get_notifications_track_change");
}

/**
 * Toggle native track-change toasts. Takes effect on the **next**
 * track change; no toast fires for the currently playing track to
 * avoid spamming the user right after the flip.
 */
export function setNotificationsTrackChange(enabled: boolean): Promise<void> {
  return announceSettingWrite(
    invoke<void>("set_notifications_track_change", { enabled }),
  );
}
