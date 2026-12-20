import { DesktopLyricsCard } from "../DesktopLyricsCard";
import { EstimatedKaraokeCard } from "../EstimatedKaraokeCard";
import { FullscreenLyricsCenteringCard } from "../FullscreenLyricsCenteringCard";
import { LyricsExpressiveMotionCard } from "../LyricsExpressiveMotionCard";
import { HeldNoteGlowCard } from "../HeldNoteGlowCard";
import { LyricsDestinationCard } from "../LyricsDestinationCard";
import { LyricsHighlightColorCard } from "../LyricsHighlightColorCard";
import { SettingsCategoryHeader } from "../SettingsCategoryHeader";
import { SettingsGroup } from "../SettingsGroup";

export function LyricsSection({ targetGroup }: { targetGroup: string | null }) {
  return (
    <section
      aria-labelledby="settings-heading-media"
      className="settings-category"
    >
      <SettingsCategoryHeader category="media" />
      <SettingsGroup id="lyrics" reveal={targetGroup === "lyrics"}>
        <LyricsDestinationCard />
      </SettingsGroup>
      <SettingsGroup
        id="lyricsDisplay"
        reveal={targetGroup === "lyricsDisplay"}
      >
        <FullscreenLyricsCenteringCard />
        <LyricsExpressiveMotionCard />
        <EstimatedKaraokeCard />
        <HeldNoteGlowCard />
        <LyricsHighlightColorCard />
      </SettingsGroup>
      <SettingsGroup
        id="desktopLyrics"
        reveal={targetGroup === "desktopLyrics"}
      >
        <DesktopLyricsCard />
      </SettingsGroup>
    </section>
  );
}
