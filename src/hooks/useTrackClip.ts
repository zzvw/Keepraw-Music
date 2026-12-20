import { useEffect, useState } from "react";

import {
  getTrackClip,
  type ClipSource,
} from "../lib/tauri/clip";
import type { Track } from "../lib/tauri/track";
import { useProfile } from "./useProfile";

export function useTrackClip(track: Track | null): ClipSource | null {
  const trackId = track && track.id >= 0 ? track.id : null;
  const filePath = track?.file_path;
  const { activeProfile } = useProfile();
  const profileId = activeProfile?.id ?? null;
  const [found, setFound] = useState<{
    key: string;
    clip: ClipSource | null;
  } | null>(null);
  const key = trackId === null ? null : `${profileId}:${trackId}:${filePath}`;

  useEffect(() => {
    if (key === null || trackId === null) return;
    let cancelled = false;
    getTrackClip(trackId)
      .then((clip): ClipSource | null => clip && { kind: "local", localPath: clip.localPath })
      .then((clip) => {
        if (!cancelled) setFound({ key, clip });
      })
      .catch((err) => {
        console.error("[useTrackClip] lookup failed", err);
        if (!cancelled) setFound({ key, clip: null });
      });
    return () => {
      cancelled = true;
    };
  }, [key, trackId]);

  return found !== null && found.key === key ? found.clip : null;
}
