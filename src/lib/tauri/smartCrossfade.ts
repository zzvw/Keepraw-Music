import { invoke } from "./invoke";

import { announceSettingWrite } from "../settingWrites";

export function getSmartCrossfade(): Promise<boolean> {
  return invoke<boolean>("player_get_smart_crossfade");
}

export function setSmartCrossfade(
  enabled: boolean,
  expectedProfileId: number | null = null,
): Promise<void> {
  return announceSettingWrite(
    invoke<void>("player_set_smart_crossfade", { enabled, expectedProfileId }),
  );
}
