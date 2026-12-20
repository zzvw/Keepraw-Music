import {
  useCallback,
  useEffect,
  useMemo,
  useState,
  type CSSProperties,
} from "react";
import { useTranslation } from "react-i18next";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { ViewId } from "../../../../types";
import { useProfile } from "../../../../hooks/useProfile";
import { useLibrary } from "../../../../hooks/useLibrary";
import { usePlayer } from "../../../../hooks/usePlayer";
import { useSkin } from "../../../../hooks/useSkin";
import { useProfileStats } from "../../../../hooks/useProfileStats";
import {
  listAlbums,
  listRecentPlays,
  type AlbumRow,
  type RecentPlay,
} from "../../../../lib/tauri/browse";
import {
  playerGetQueue,
  playerJumpToIndex,
  type QueueTrackPayload,
} from "../../../../lib/tauri/player";
import { recentPlayToTrack } from "../recentPlayToTrack";
import { FirstStepsCard } from "../../../discovery/FirstStepsCard";
import { EditorialMasthead } from "../EditorialMasthead";
import { ListeningCanvas, type StripAlbum } from "./ListeningCanvas";
import { RecentlyAdded } from "./RecentlyAdded";
import { ListeningHistory } from "./ListeningHistory";
import { coverUrl } from "./format";
import { useCoverGlow } from "./useCoverGlow";

interface FluidHomeProps {
  onNavigate: (view: ViewId) => void;
  onNavigateToPlaylists: () => void;
  onNavigateToAlbum: (albumId: number) => void;
  onNavigateToArtist: (artistId: number) => void;
}

const RECENT_LIMIT = 16;
const ALBUMS_LIMIT = 9;

const rise = (i: number): CSSProperties => ({ ["--i" as string]: i });

export function FluidHome({
  onNavigate,
  onNavigateToAlbum,
  onNavigateToArtist,
}: FluidHomeProps) {
  const { t } = useTranslation();
  const { skin } = useSkin();
  const { activeProfile } = useProfile();
  const { libraries } = useLibrary();
  const {
    currentTrack,
    isPlaying,
    playbackState,
    durationMs,
    togglePlayback,
    playTracks,
  } = usePlayer();

  const [recentPlays, setRecentPlays] = useState<RecentPlay[]>([]);
  const [recentPlaysLoading, setRecentPlaysLoading] = useState(true);
  const [recentAlbums, setRecentAlbums] = useState<AlbumRow[]>([]);
  const [recentAlbumsLoading, setRecentAlbumsLoading] = useState(true);
  const { liked_count: likedCount } = useProfileStats();
  const [queue, setQueue] = useState<QueueTrackPayload[]>([]);
  // Absolute index of `queue[0]` in the player's queue, for the jump.
  const [queueBase, setQueueBase] = useState(0);

  const profileId = activeProfile?.id;
  const hasLibrary = libraries.length > 0;

  // Recent plays + counters: same triggers as the classic Home, so the
  // page updates in lockstep with the history view.
  useEffect(() => {
    let cancelled = false;
    listRecentPlays(null, RECENT_LIMIT)
      .then((rows) => {
        if (!cancelled) setRecentPlays(rows);
      })
      .catch((err) => console.error("[FluidHome] list recent plays", err))
      .finally(() => {
        if (!cancelled) setRecentPlaysLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [profileId, playbackState]);

  // Recently added — refetched when any library is rescanned.
  const librariesSignature = libraries
    .map((l) => `${l.id}:${l.updated_at}`)
    .join(",");
  useEffect(() => {
    if (!hasLibrary) return;
    let cancelled = false;
    listAlbums(null, { orderBy: "added_at", direction: "desc" })
      .then((rows) => {
        if (!cancelled) setRecentAlbums(rows.slice(0, ALBUMS_LIMIT));
      })
      .catch((err) => console.error("[FluidHome] list albums", err))
      .finally(() => {
        if (!cancelled) setRecentAlbumsLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [hasLibrary, librariesSignature]);

  // Up next: the queue after the cursor, kept current through the
  // backend's queue events.
  useEffect(() => {
    let cancelled = false;
    const refresh = () => {
      playerGetQueue()
        .then((snap) => {
          if (cancelled) return;
          const base = snap.current_index >= 0 ? snap.current_index + 1 : 0;
          setQueueBase(base);
          setQueue(snap.items.slice(base, base + 3));
        })
        .catch(() => {
          // No queue yet: nothing to show.
        });
    };
    refresh();
    const unlistens: UnlistenFn[] = [];
    Promise.all([
      listen("player:queue-changed", refresh),
      listen("player:track-changed", refresh),
    ])
      .then((fns) => {
        if (cancelled) fns.forEach((fn) => fn());
        else unlistens.push(...fns);
      })
      .catch((err) => console.error("[FluidHome] listen failed", err));
    return () => {
      cancelled = true;
      unlistens.forEach((fn) => fn());
    };
  }, [profileId]);

  // The canvas is about the playing track, or the last played one when
  // nothing is loaded (a fresh launch): "Lire" then starts it.
  const lastPlayed = recentPlays[0] ?? null;
  const canvasTrack =
    currentTrack ?? (lastPlayed ? recentPlayToTrack(lastPlayed) : null);
  const isCurrent = currentTrack != null && canvasTrack === currentTrack;
  useCoverGlow(canvasTrack ? coverUrl(canvasTrack) : null);

  const playRecent = useCallback(
    async (index: number) => {
      if (recentPlays.length === 0) return;
      const tracks = recentPlays.map(recentPlayToTrack);
      await playTracks(tracks, index, { type: "library", id: null });
    },
    [recentPlays, playTracks],
  );

  const handleResume = useCallback(() => {
    if (isCurrent) void togglePlayback();
    else if (lastPlayed) void playRecent(0);
  }, [isCurrent, lastPlayed, togglePlayback, playRecent]);

  // The last five distinct records, each pointing at the play to start.
  const strip = useMemo<StripAlbum[]>(() => {
    const seen = new Set<number>();
    const out: StripAlbum[] = [];
    recentPlays.forEach((p, i) => {
      if (p.album_id == null || seen.has(p.album_id)) return;
      seen.add(p.album_id);
      out.push({
        albumId: p.album_id,
        title: p.album_title ?? p.title,
        artist: p.artist_name,
        artwork_path: p.artwork_path,
        artwork_path_1x: p.artwork_path_1x,
        artwork_path_2x: p.artwork_path_2x,
        playIndex: i,
      });
    });
    return out.slice(0, 5);
  }, [recentPlays]);

  const totalTracks = libraries.reduce((s, l) => s + l.track_count, 0);
  const totalAlbums = libraries.reduce((s, l) => s + l.album_count, 0);
  const statsLine = [
    t("sidebar.library.tracksCount", { count: totalTracks }),
    t("sidebar.library.popover.albums", { count: totalAlbums }),
    t("home.fluid.liked", { count: likedCount }),
  ];

  // The broadsheet masthead over the canvas: a piece of the preset, not
  // of a skin id — the date moves up into its strip and the canvas
  // cover gets its "Fig." caption.
  const masthead = skin.fluid?.greeting === "masthead";

  return (
    <div className="mx-auto max-w-[1680px] space-y-14 pb-10 animate-fade-in">
      <div className="fe-rise" style={rise(0)}>
        {masthead && <EditorialMasthead />}
        <ListeningCanvas
          profileName={activeProfile?.name ?? ""}
          statsLine={statsLine}
          masthead={masthead}
          track={canvasTrack}
          isCurrent={isCurrent}
          isPlaying={isPlaying}
          durationMs={durationMs}
          onResume={handleResume}
          onOpenAlbum={onNavigateToAlbum}
          onNavigateToArtist={onNavigateToArtist}
          upNext={queue}
          onPlayQueueItem={(i) =>
            playerJumpToIndex(queueBase + i).catch((err) =>
              console.error("[FluidHome] jump failed", err),
            )
          }
          strip={strip}
          onPlayStrip={(i) => void playRecent(i)}
        />
      </div>

      {/* First steps — the features worth finding, ticked as they are
          used. Renders nothing once closed or complete. */}
      <div className="fe-rise empty:hidden" style={rise(2)}>
        <FirstStepsCard />
      </div>

      {hasLibrary && (
        <div className="fe-rise" style={rise(5)}>
          <RecentlyAdded
            albums={recentAlbums}
            loading={recentAlbumsLoading}
            onNavigateToAlbum={onNavigateToAlbum}
            onSeeAll={() => onNavigate("library")}
          />
        </div>
      )}

      <div className="fe-rise" style={rise(6)}>
        <ListeningHistory
          plays={recentPlays}
          loading={recentPlaysLoading}
          currentTrackId={currentTrack?.id ?? null}
          onPlay={(i) => void playRecent(i)}
          onNavigateToArtist={onNavigateToArtist}
          onSeeAll={() => onNavigate("recent")}
        />
      </div>
    </div>
  );
}
