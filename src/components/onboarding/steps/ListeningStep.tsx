import { useTranslation } from "react-i18next";
import { useProfileScopedToggle } from "../../../hooks/useProfileScopedToggle";
import { SETTINGS } from "../../../lib/settingsRegistry";
import {
  playerGetAudioSettings,
  playerSetCrossfade,
  playerSetReplayGain,
} from "../../../lib/tauri/player";
import { FeatureCard } from "../../discovery/FeatureCard";
import { StepHeading } from "./StepHeading";

/**
 * The fade a "crossfade" card turns on. Settings → Playback keeps the
 * slider (0-12 s); the card is a yes or no, and a yes needs a length.
 */
const CROSSFADE_ON_SECONDS = 6;

// The reads and writes, at module level so their identity is stable.
const readCrossfade = () =>
  playerGetAudioSettings().then((s) => s.crossfade_ms > 0);
const writeCrossfade = (on: boolean, profileId: number | null) =>
  playerSetCrossfade(on ? CROSSFADE_ON_SECONDS : 0, profileId);
const readReplayGain = () => playerGetAudioSettings().then((s) => s.replaygain);
export function ListeningStep({ onTouch }: { onTouch: () => void }) {
  const { t } = useTranslation();
  const crossfade = useProfileScopedToggle(readCrossfade, writeCrossfade, {
    label: "Onboarding crossfade",
    fallback: SETTINGS["audio.crossfade_ms"].defaultValue > 0,
  });
  const replayGain = useProfileScopedToggle(
    readReplayGain,
    playerSetReplayGain,
    {
      label: "Onboarding replaygain",
      fallback: SETTINGS["audio.replaygain"].defaultValue,
    },
  );

  return (
    <div>
      <StepHeading
        title={t("onboarding.listening.title")}
        lede={t("onboarding.listening.lede")}
      />
      <div className="mt-7 grid grid-cols-1 gap-3 sm:grid-cols-2">
        <FeatureCard
          art="crossfade"
          title={t("onboarding.listening.crossfade.title")}
          benefit={t("onboarding.listening.crossfade.benefit", {
            seconds: CROSSFADE_ON_SECONDS,
          })}
          checked={crossfade.enabled}
          disabled={!crossfade.hydrated}
          onToggle={() => {
            onTouch();
            crossfade.toggle();
          }}
        />
        <FeatureCard
          art="replaygain"
          title={t("onboarding.listening.replaygain.title")}
          benefit={t("onboarding.listening.replaygain.benefit")}
          checked={replayGain.enabled}
          disabled={!replayGain.hydrated}
          onToggle={() => {
            onTouch();
            replayGain.toggle();
          }}
        />
      </div>
    </div>
  );
}
