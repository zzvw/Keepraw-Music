import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import {
  Play,
  Shuffle,
  Edit2,
  Trash2,
  Music2,
  Download,
  CopyPlus,
} from "lucide-react";
import { arrayMove } from "@dnd-kit/sortable";
import { Tooltip } from "../common/Tooltip";
import { ShareImageButton } from "../common/ShareImageButton";
import { renderCollectionCard } from "../../lib/collectionCard";
import { EmptyState } from "../common/EmptyState";
import { CreatePlaylistModal } from "../common/CreatePlaylistModal";
import { SmartRuleSummary } from "../common/SmartRuleSummary";
import { SelectionActionBar } from "../common/SelectionActionBar";
import { usePlayer } from "../../hooks/usePlayer";
import { usePlaylist } from "../../hooks/usePlaylist";
import { useTrackContextMenu } from "../../hooks/useTrackContextMenu";
import { useTrackUpdated } from "../../hooks/useTrackUpdated";
import { useDetailRatingColumn } from "../../hooks/useDetailRatingColumn";
import { useMultiSelect } from "../../hooks/useMultiSelect";
import { useSelectAllShortcut } from "../../hooks/useSelectAllShortcut";
import { listLikedTrackIds, toggleLikeTrack } from "../../lib/tauri/track";
import {
  exportPlaylistM3u,
  getPlaylist,
  listPlaylistPlaceholders,
  removePlaylistPlaceholder,
  reorderPlaylistTrack,
  smartFamilyStyle,
  smartPlaylistKind,
  type Playlist,
  type PlaylistPlaceholder,
} from "../../lib/tauri/playlist";
import { pickSaveFile } from "../../lib/tauri/dialog";
import {
  resolvePlaylistColor,
} from "../../lib/playlistVisuals";
import { PlaylistIcon } from "../../lib/PlaylistIcon";
import { resolveArtwork, resolveRemoteImage } from "../../lib/tauri/artwork";
import { useSortMemory } from "../../hooks/useSortMemory";
import { useCreatePlaylistFromModal } from "../../hooks/useCreatePlaylistFromModal";
import {
  playlistGradient,
  usePlaylistAccent,
} from "../../hooks/usePlaylistAccent";
import { formatPlaylistDuration } from "../../lib/playlistDuration";
import {
  type PlaylistSortMode,
  type PlaylistTrack,
} from "./playlist/playlistTypes";
import { PlaylistTrackTable } from "./playlist/PlaylistTrackTable";
import { PlaylistSortMenu } from "./playlist/PlaylistSortMenu";
import { PlaylistSkeleton } from "./playlist/PlaylistSkeleton";

const PLAYLIST_SORT_MODES: ReadonlyArray<PlaylistSortMode> = [
  "custom",
  "title",
  "artist",
  "album",
  "added_at",
  "duration_ms",
  "filename",
];

/** What "Keep as playlist" copies out of a mix: in the order shown, local
 *  rows only — a mix holds library tracks, and a copy is what the user
 *  sees right now. */
function keptMixTrackIds(tracks: PlaylistTrack[]): number[] {
  return tracks
    .filter((track) => track.source !== "remote" && track.id > 0)
    .map((track) => track.id);
}

/** Cross-platform basename — handles both Windows (`\`) and POSIX
 *  (`/`) separators since profiles can ship libraries scanned on
 *  either OS, and an imported `.keepraw` archive may cross
 *  platforms. */
function basename(path: string): string {
  const slash = path.lastIndexOf("/");
  const back = path.lastIndexOf("\\");
  return path.slice(Math.max(slash, back) + 1);
}

function isPlaylistSortMode(value: string): value is PlaylistSortMode {
  return (PLAYLIST_SORT_MODES as readonly string[]).includes(value);
}

interface PlaylistViewProps {
  playlistId: number | null;
  /** Set instead of `playlistId` when the playlist is the bound server's.
   *  Exactly one of the two is ever set: they are two catalogues, not two
   *  ids for one playlist. */
  /** Called when the active playlist gets deleted so AppLayout can swap. */
  onAfterDelete: () => void;
  onNavigateToAlbum: (albumId: number) => void;
  onNavigateToArtist: (artistId: number) => void;
}

/**
 * One playlist's detail, from the device or from the bound server.
 *
 * The server's playlists had a view of their own until now. That twin was
 * the one case in the series where the copy was the *richer* of the two —
 * it had an inline rename, a per-row remove and a live catalogue search
 * the local view has no equivalent for — so absorbing it means keeping
 * those, not dropping them: they are remote-only affordances here, gated
 * the same way the local-only ones are.
 */
export function PlaylistView({
  playlistId,
  onAfterDelete,
  onNavigateToAlbum,
  onNavigateToArtist,
}: PlaylistViewProps) {
  const { t } = useTranslation();
  const createFromModal = useCreatePlaylistFromModal();
  const { playTracks, currentTrack, toggleShuffle, isShuffled, isPlaying } =
    usePlayer();
  const { enabled: ratingColumn } = useDetailRatingColumn();
  const {
    updatePlaylist,
    deletePlaylist,
    getPlaylistTracks,
    playlists,
    removeTrackFromPlaylist,
    addTracksToPlaylist,
    refresh: refreshPlaylists,
  } = usePlaylist();
  // "Keep as playlist" on a mix: a smart playlist rebuilds itself, so the
  // tracks it holds today are gone at the next refresh unless copied.
  const [isKeepOpen, setIsKeepOpen] = useState(false);

  const [playlist, setPlaylist] = useState<Playlist | null>(null);
  const [tracks, setTracks] = useState<PlaylistTrack[]>([]);
  // Entries of an imported playlist the library does not hold yet. Shown
  // in their place, never played, never counted as tracks.
  const [placeholders, setPlaceholders] = useState<PlaylistPlaceholder[]>([]);
  // Init `true` so the skeleton paints on first render — the
  // not-found EmptyState (`playlist == null && !isLoading` early return
  // a few lines down) is also predicated on this flag, so leaving it
  // `false` here would flash "playlist not found" for one frame
  // before the fetch effect schedules.
  const [isLoading, setIsLoading] = useState(true);
  // Per-playlist sort mode, persisted in `profile_setting['sort.playlist:<id>']`
  // via `useSortMemory`. The hook keeps a `direction` field for API
  // symmetry with the library view, but the playlist UI only exposes
  // the orderBy axis — direction is implied by the mode (title/artist/
  // album = asc, added_at/duration_ms = desc, custom = stored order).
  const sortContextKey = playlistId != null
      ? `playlist:${playlistId}`
      : "playlist:none";
  const playlistSort = useSortMemory(sortContextKey, {
    orderBy: "custom",
    direction: "asc",
  });
  // The modes offered depend on the source, so a persisted value is
  // checked against the list actually on screen — not just against the
  // union — or a server playlist could restore a sort its menu no longer
  // offers and show a mode nothing selects.
  const sortModes = PLAYLIST_SORT_MODES;
  const rawSortMode = playlistSort.sort.orderBy;
  const sortMode: PlaylistSortMode =
    isPlaylistSortMode(rawSortMode) && sortModes.includes(rawSortMode)
      ? rawSortMode
      : "custom";
  const setSortMode = useCallback(
    (mode: PlaylistSortMode) => {
      playlistSort.setSort({ orderBy: mode, direction: "asc" });
    },
    [playlistSort],
  );
  const [isEditOpen, setIsEditOpen] = useState(false);
  const [confirmDelete, setConfirmDelete] = useState(false);
  const [likedIds, setLikedIds] = useState<Set<number>>(new Set());
  const [isDeleting, setIsDeleting] = useState(false);
  // Bumped by the `track:updated` listener and by every remote write, to
  // flip the fetch effect's deps and pull a fresh snapshot when neither
  // the playlist id nor its `updated_at` changed.
  const [refetchKey, setRefetchKey] = useState(0);
  const selection = useMultiSelect<PlaylistTrack>();
  const confirmTimeoutRef = useRef<number | null>(null);
  // Latest tracks snapshot kept in a ref so row callbacks (play, reorder)
  // can stay reference-stable across optimistic reorders. Without this
  // they'd close over `tracks` and bust the memo() on every row each time
  // the array changes mid-drag.
  const tracksRef = useRef<PlaylistTrack[]>(tracks);
  useEffect(() => {
    tracksRef.current = tracks;
  }, [tracks]);

  // Client-side sort. "custom" preserves the stored order verbatim;
  // every other mode is a stable JS sort by the relevant field. The
  // comparator picks an axis-appropriate direction (alphabetical for
  // title/artist/album, most-recent-first for added_at, longest-first
  // for duration) so the dropdown stays single-axis — the screen we
  // mirror (Spotify) doesn't expose a direction toggle either.
  const displayTracks = useMemo<PlaylistTrack[]>(() => {
    if (sortMode === "custom") return tracks;
    const collator = new Intl.Collator(undefined, {
      numeric: true,
      sensitivity: "base",
    });
    const sorted = [...tracks];
    switch (sortMode) {
      case "title":
        sorted.sort((a, b) => collator.compare(a.title, b.title));
        break;
      case "artist":
        sorted.sort((a, b) =>
          collator.compare(a.artist_name ?? "", b.artist_name ?? ""),
        );
        break;
      case "album":
        sorted.sort((a, b) =>
          collator.compare(a.album_title ?? "", b.album_title ?? ""),
        );
        break;
      case "added_at":
        sorted.sort((a, b) => (b.added_at ?? 0) - (a.added_at ?? 0));
        break;
      case "duration_ms":
        sorted.sort((a, b) => (b.duration_ms ?? 0) - (a.duration_ms ?? 0));
        break;
      case "filename":
        // Numeric collator gives a natural order on "1 …", "2 …",
        // "10 …" filenames — the most common manual-numbering scheme
        // (matches Explorer / Finder behaviour). Sorted on the basename
        // only so users grouping by parent folder still see filename
        // order, not full-path lexicographic order.
        sorted.sort((a, b) =>
          collator.compare(basename(a.file_path), basename(b.file_path)),
        );
        break;
    }
    return sorted;
  }, [tracks, sortMode]);
  const displayTracksRef = useRef<PlaylistTrack[]>(displayTracks);
  useEffect(() => {
    displayTracksRef.current = displayTracks;
  }, [displayTracks]);

  useEffect(() => {
    return () => {
      if (confirmTimeoutRef.current != null) {
        window.clearTimeout(confirmTimeoutRef.current);
      }
    };
  }, []);

  // Load liked IDs so hearts render correctly. The liked list is keyed by
  // rowid, so it says nothing about a server track — whose heart reads
  // `remote_starred` off the row instead.
  useEffect(() => {
    listLikedTrackIds()
      .then((ids) => setLikedIds(new Set(ids)))
      .catch(() => {});
  }, [playlistId]);

  // Clear selection when switching playlists.
  const clearSelection = selection.clear;
  useEffect(() => {
    clearSelection();
  }, [playlistId, clearSelection]);

  const handleRowSelect = useCallback(
    (track: PlaylistTrack, e: React.MouseEvent) => {
      // Selection is keyed by rowid and every action it feeds is local.
      if (track.source === "remote") return;
      // Range selection follows what the user sees on screen — sorting
      // doesn't change which rows belong to the visual range between
      // anchor and target, so the displayed array is the right input.
      const items = displayTracksRef.current;
      if (e.shiftKey) {
        selection.selectRange(track.id, items);
      } else if (e.ctrlKey || e.metaKey) {
        selection.toggleOne(track.id);
      } else {
        selection.setSingle(track.id);
      }
    },
    [selection],
  );

  const handleToggleLike = useCallback(async (track: PlaylistTrack) => {
    const nowLiked = await toggleLikeTrack(track.id);
    setLikedIds((prev) => {
      const next = new Set(prev);
      if (nowLiked) next.add(track.id);
      else next.delete(track.id);
      return next;
    });
  }, []);

  const handleExportM3u = useCallback(async () => {
    if (!playlist) return;
    const safeName =
      playlist.name.replace(/[\\/:*?"<>|]/g, "_").trim() || "playlist";
    const dest = await pickSaveFile(
      `${safeName}.m3u8`,
      ["m3u8", "m3u"],
      t("playlistView.export.dialogTitle"),
    );
    if (!dest) return;
    try {
      await exportPlaylistM3u(playlist.id, dest);
    } catch (err) {
      console.error("[PlaylistView] export m3u failed", err);
    }
  }, [playlist, t]);

  // A track moved or removed moves the placeholders beside it, on the
  // backend, in the same write: read them again rather than re-deriving
  // where each one went.
  // An answer about a playlist the user has since left is dropped: it
  // would draw that playlist's placeholders, and their remove buttons, in
  // this one.
  const shownPlaylistIdRef = useRef(playlistId);
  useEffect(() => {
    shownPlaylistIdRef.current = playlistId;
  }, [playlistId]);
  const reloadPlaceholders = useCallback((pid: number) => {
    listPlaylistPlaceholders(pid)
      .then((list) => {
        if (shownPlaylistIdRef.current === pid) setPlaceholders(list);
      })
      .catch((err) =>
        console.error("[PlaylistView] reload placeholders failed", err),
      );
  }, []);

  const handleRemovePlaceholder = useCallback(async (placeholderId: number) => {
    try {
      await removePlaylistPlaceholder(placeholderId);
      setPlaceholders((prev) => prev.filter((p) => p.id !== placeholderId));
    } catch (err) {
      console.error("[PlaylistView] remove placeholder failed", err);
    }
  }, []);

  const handleRemoveFromPlaylist = useCallback(
    async (pid: number, trackId: number) => {
      try {
        await removeTrackFromPlaylist(pid, trackId);
        setTracks((prev) => prev.filter((t) => t.id !== trackId));
        reloadPlaceholders(pid);
      } catch (err) {
        console.error("[PlaylistView] remove track from playlist failed", err);
      }
    },
    [removeTrackFromPlaylist, reloadPlaceholders],
  );

  const handleReorder = useCallback(
    (fromIdx: number, toIdx: number) => {
      if (fromIdx === toIdx) return;
      const current = tracksRef.current;
      const moved = current[fromIdx];
      if (!moved) return;
      // Optimistic local reorder so the row settles in place before
      // the round-trip; on failure both sides roll the move back.
      setTracks((prev) => arrayMove(prev, fromIdx, toIdx));
      const rollback = (err: unknown) => {
        console.error("[PlaylistView] reorder failed", err);
        setTracks((prev) => arrayMove(prev, toIdx, fromIdx));
      };
      if (playlistId == null) return;
      reorderPlaylistTrack(playlistId, moved.id, toIdx)
        .then(() => reloadPlaceholders(playlistId))
        .catch(rollback);
    },
    [playlistId, reloadPlaceholders],
  );

  const isCustomOrder = sortMode === "custom";

  const handlePlayTrackByIndex = useCallback(
    (index: number) => {
      // Play in the order the user is seeing — not the stored order —
      // so a sort-by-Title view enqueues the alphabetical sequence and
      // "next" stays sensible.
      const current = displayTracksRef.current;
      if (index < 0 || index >= current.length) return;
      if (playlistId == null) return;
      void playTracks(current, index, { type: "playlist", id: playlistId });
    },
    [playTracks, playlistId],
  );

  // Playing a row clears the selection its own click made (#897): the
  // first click of the double-click selects the row, and the blue
  // selection then hides its green "now playing". A stable callback, as
  // the handler it wraps, so the virtualised table is not re-rendered.
  const handlePlayRow = useCallback(
    (index: number) => {
      handlePlayTrackByIndex(index);
      clearSelection();
    },
    [handlePlayTrackByIndex, clearSelection],
  );

  const handleLikedChanged = useCallback(
    (trackId: number, nowLiked: boolean) =>
      setLikedIds((prev) => {
        const next = new Set(prev);
        if (nowLiked) next.add(trackId);
        else next.delete(trackId);
        return next;
      }),
    [],
  );

  const trackContextMenu = useTrackContextMenu({
    likedIds,
    onLikedChanged: handleLikedChanged,
    onNavigateToAlbum,
    onNavigateToArtist,
    currentPlaylistId: playlistId,
    onRemoveFromPlaylist: handleRemoveFromPlaylist,
    selectedTrackIds: [...selection.selectedIds],
  });
  const onContextMenuRow = trackContextMenu.open;
  const onRowMenuKey = trackContextMenu.openFromKeyboard;

  // Fetch playlist + its tracks whenever the focused id changes. Also
  // re-runs when the playlist list itself updates (e.g. after rename via
  // `updatePlaylist`) so the header reflects the new metadata without a
  // manual refresh.
  const playlistsSignature = playlists
    .map((p) => `${p.id}:${p.updated_at}`)
    .join(",");
  // Local churn says nothing about a server playlist, and refetching one
  // over it would be a network round-trip for a signal that cannot
  // concern it. Its own refreshes travel through `refetchKey`.
  const refreshSignature = playlistsSignature;
  useTrackUpdated(useCallback(() => setRefetchKey((k) => k + 1), []));

  /**
   * Which playlist the snapshot below belongs to.
   *
   * `remote` is derived from the props and flips the instant navigation
   * happens, while `playlist` and `tracks` still hold the previous
   * playlist — so a play or a reorder in that window would take the remote
   * branch over local rows and hand the server ids that do not exist.
   * The key is the *identity* only: a refetch of the same playlist (a tag
   * edit, a rename, a cover change) leaves it matching, so the table does
   * not blink back to a skeleton on every one.
   */
  const playlistKey = `local:${playlistId}`;
  const [loadedKey, setLoadedKey] = useState<string | null>(null);

  // Ctrl+A, once this playlist's local rows are on screen: during the
  // load the previous playlist's are still in state, and on a server
  // playlist it would only clear the selection.
  useSelectAllShortcut(
    loadedKey === playlistKey &&
      displayTracks.some((track) => track.source !== "remote"),
    () =>
      selection.selectAll(
        displayTracksRef.current.filter((track) => track.source !== "remote"),
      ),
  );

  useEffect(() => {
    let cancelled = false;
    if (playlistId == null) {
      // eslint-disable-next-line react-hooks/set-state-in-effect
      setPlaylist(null);
      setTracks([]);
      setPlaceholders([]);
      return;
    }
    (async () => {
      setIsLoading(true);
      try {
          const [pl, items, waiting] = await Promise.all([
            getPlaylist(playlistId),
            getPlaylistTracks(playlistId),
            // The placeholders are an extra: a failure to read them leaves
            // the playlist on screen, without them, rather than "not found".
            listPlaylistPlaceholders(playlistId).catch((err) => {
              console.error("[PlaylistView] load placeholders failed", err);
              return [] as PlaylistPlaceholder[];
            }),
          ]);
          if (cancelled) return;
          setPlaylist(pl);
          setTracks(items);
          setPlaceholders(waiting);
        if (!cancelled) setLoadedKey(playlistKey);
      } catch (err) {
        if (!cancelled) {
          console.error("[PlaylistView] failed to load playlist", err);
          setPlaylist(null);
          setTracks([]);
          setPlaceholders([]);
          // Stamped on failure too: the not-found state below is a loaded
          // answer about *this* playlist, and leaving the key behind would
          // hold the skeleton forever instead of showing it.
          setLoadedKey(playlistKey);
        }
      } finally {
        if (!cancelled) setIsLoading(false);
      }
    })();
    return () => {
      cancelled = true;
    };
  }, [
    playlistId,
    playlistKey,
    refreshSignature,
    getPlaylistTracks,
    refetchKey,
  ]);

  // Pre-translated table labels — pulled out before any early return so
  // the hook order stays stable across render branches.
  const unknownLabel = t("library.table.unknown");
  const likeLabel = t("liked.like");
  const unlikeLabel = t("liked.unlike");
  const reorderLabel = t("playlistView.actions.reorder");
  // A server track can be in a playlist before its metadata has been
  // fetched, so an empty title means "not known yet", not "untitled".
  const placeholderLabels = useMemo(
    () => ({
      missing: t("playlistView.placeholder.missing"),
      remove: t("playlistView.placeholder.remove"),
    }),
    [t],
  );
  const headerLabels = useMemo(
    () => ({
      number: t("library.table.number"),
      title: t("library.table.title"),
      artist: t("library.table.artist"),
      album: t("library.table.album"),
      rating: t("library.columns.rating"),
      duration: t("library.table.duration"),
    }),
    [t],
  );

  // Remote only: up to four distinct track covers for the header mosaic —
  // the same auto-generated look a local playlist's cover has, composed
  // from the artwork we already hold rather than from a server cover,
  // which does not exist. Deduplicated so a single-album playlist does
  // not show the same tile four times.
  const localAccentArtwork = resolveRemoteImage(playlist?.cover_path, null);

  // The share card's collage: the same covers the header shows. A server
  // track has no local path, only the hash of a cover the app caches on
  // disk, so those are resolved first — read at share time, since that is
  // a round-trip per cover and most visits never share.
  const shareCollageSrcs = async (): Promise<string[]> => {
    return [
      ...new Set(
        tracks
          .map((tr) =>
            resolveArtwork(
              { x1: tr.artwork_path_1x, x2: tr.artwork_path_2x },
              "2x",
            ),
          )
          .filter((src): src is string => src != null),
      ),
    ].slice(0, 4);
  };
  const accent = usePlaylistAccent(
    localAccentArtwork,
    playlist?.color_id ?? "violet",
    playlist?.color_mode === "manual" ? "manual" : "auto",
  );

  if (playlistId == null) {
    return (
      <EmptyState
        icon={<Music2 size={40} />}
        title={t("playlistView.noneTitle")}
        description={t("playlistView.noneDescription")}
        className="py-20"
      />
    );
  }

  // Predicated on the stamp as well as the flag: without it, one render
  // between navigating away from a playlist that failed to load and the
  // next fetch starting would flash "not found" about the new one.
  if (playlist == null && !isLoading && loadedKey === playlistKey) {
    return (
      <EmptyState
        icon={<Music2 size={40} />}
        title={t("playlistView.notFoundTitle")}
        description={t(
          "playlistView.notFoundDescription",
        )}
        className="py-20"
      />
    );
  }

  // The snapshot still belongs to the playlist we came from. Nothing below
  // may read it — see `playlistKey`.
  if (!playlist || loadedKey !== playlistKey) {
    return <PlaylistSkeleton t={t} />;
  }

  // How many of these tracks are already on this disk. Counted here rather
  // than stored, so removing a copy from Settings is reflected without this
  // view having to hear about it.


  const color = resolvePlaylistColor(playlist.color_id);
  const totalDurationMs = playlist.total_duration_ms;

  // The header's controls take the header's ink, not the page's greys.
  // They cannot count on their own ground: the Liquid skin repaints every
  // `rounded-*` box inside `main` as translucent glass, so under it these
  // sit straight on the accent, and a zinc grey on a saturated red is not
  // readable. Tying them to the ink makes them legible whatever colour
  // the artwork produced, on every skin.
  // 85 %, the floor the palette is measured against (see
  // usePlaylistAccent) — not a fainter rest state, which would put these
  // below the contrast the header guarantees. Hover takes them to full.
  const headerControl =
    "text-neutral-900/85 hover:text-neutral-900 hover:bg-neutral-900/10 dark:text-white/85 dark:hover:text-white dark:hover:bg-white/15";

  const handlePlayAll = async () => {
    if (displayTracks.length === 0) return;
    if (playlistId == null) return;
    await playTracks(displayTracks, 0, { type: "playlist", id: playlistId });
  };

  const handleShufflePlay = async () => {
    if (displayTracks.length === 0 || playlistId == null) return;
    await playTracks(displayTracks, 0, { type: "playlist", id: playlistId });
    // Only when it is off. `player_toggle_shuffle` really toggles — it
    // reads the current mode and returns the opposite — so calling it
    // unconditionally turned shuffle OFF for anyone who already had it
    // on, and played the playlist in order instead.
    if (!isShuffled) await toggleShuffle();
  };

  const handleEditSubmit = async (data: {
    name: string;
    description: string;
    colorId: string;
    colorMode: "auto" | "manual";
    iconId: string;
  }) => {
    if (playlistId == null) return;
    try {
      await updatePlaylist(playlistId, {
        name: data.name,
        description: data.description || null,
        color_id: data.colorId,
        color_mode: data.colorMode,
        icon_id: data.iconId,
      });
    } catch (err) {
      console.error("[PlaylistView] update failed", err);
      throw err;
    }
  };

  /**
   * Two-step delete: first click flips into "confirm?" with a 3 s
   * auto-revert. Second click within the window actually deletes.
   * Mirrors the LibraryView pattern.
   */
  const handleDeleteClick = async () => {
    if ((playlistId == null) || isDeleting) return;
    if (!confirmDelete) {
      setConfirmDelete(true);
      if (confirmTimeoutRef.current != null) {
        window.clearTimeout(confirmTimeoutRef.current);
      }
      confirmTimeoutRef.current = window.setTimeout(() => {
        setConfirmDelete(false);
        confirmTimeoutRef.current = null;
      }, 3000);
      return;
    }
    if (confirmTimeoutRef.current != null) {
      window.clearTimeout(confirmTimeoutRef.current);
      confirmTimeoutRef.current = null;
    }
    setIsDeleting(true);
    try {
      // Redirect away BEFORE the delete so we don't briefly render a
      // not-found state.
      onAfterDelete();
      if (playlistId != null) await deletePlaylist(playlistId);
    } catch (err) {
      console.error("[PlaylistView] delete failed", err);
    } finally {
      setIsDeleting(false);
      setConfirmDelete(false);
    }
  };

  const totalDurationLabel = formatPlaylistDuration(totalDurationMs, t);

  return (
    <div
      className="relative isolate -mx-8 -mt-8 px-8 pt-8 space-y-8 motion-safe:animate-fade-in pb-20"
      // The accent as a plain colour for a skin that draws its own
      // backdrop from it (Fluid), beside the gradients below.
      style={{
        ["--playlist-accent" as string]: `rgb(${accent.r} ${accent.g} ${accent.b})`,
      }}
    >
      {/* The backdrop, one per theme — the CSS picks, so neither needs to
          know which is on. Both let the colour carry on under the head of
          the list: the dark theme's rows are light on dark and the light
          theme's are dark on a pale tint, so both read over it. The light
          fade is the longer of the two because it has to arrive at the
          page rather than stop on it — a short one read as a dirty band.
          The header's height is a variable per breakpoint: the header
          stacks when narrow. */}
      <div
        aria-hidden="true"
        className="pointer-events-none absolute inset-x-0 top-0 -z-10 hidden dark:block [--playlist-header:640px] sm:[--playlist-header:500px] lg:[--playlist-header:370px]"
        style={{
          height: "calc(var(--playlist-header) + 300px)",
          background: playlistGradient(accent, 300, "dark"),
        }}
      />
      <div
        aria-hidden="true"
        className="pointer-events-none absolute inset-x-0 top-0 -z-10 dark:hidden [--playlist-header:560px] sm:[--playlist-header:420px] lg:[--playlist-header:290px]"
        style={{
          height: "calc(var(--playlist-header) + 260px)",
          background: playlistGradient(accent, 260, "light"),
        }}
      />
      {/* Header. Smart playlists (Daily Mix, …) ship a generated cover
          image — render it as a 96×96 tile with a "DAILY MIX" overlay
          label. User-curated playlists fall back to the icon + color
          gradient tile they always had. */}
      {(() => {
        const coverUrl = playlist
          ? resolveRemoteImage(playlist.cover_path, null)
          : null;
        const isSmart = (playlist?.is_smart ?? 0) === 1;
        return (
          <div
            data-page-hero
            className="flex flex-col gap-6 px-6 pt-10 pb-5 sm:px-8 lg:flex-row lg:items-end lg:justify-between lg:min-h-64"
          >
            {/* Cover beside the title once this block is wide enough (`@xl`
                on the `@container` wrapper), not the window: the sidebar,
                the side panels and the actions beside it narrow it, and a
                title squeezed next to the cover broke one letter per line. */}
            <div className="@container min-w-0 lg:flex-1">
              <div className="flex min-w-0 flex-col items-start gap-6 @xl:flex-row @xl:items-end">
                <div
                    className={`relative w-40 h-40 sm:w-48 sm:h-48 rounded-xl overflow-hidden shadow-xl shrink-0 flex items-center justify-center ${
                      coverUrl ? "" : `${color.tileBg} ${color.tileText}`
                    }`}
                  >
                    {coverUrl ? (
                      <>
                        <img
                          decoding="async"
                          src={coverUrl}
                          alt=""
                          className="absolute inset-0 w-full h-full object-cover"
                          loading="lazy"
                        />
                        {isSmart && (
                          <>
                            <div className="absolute inset-x-0 bottom-0 h-1/2 bg-linear-to-t from-black/70 to-transparent" />
                            <div className="absolute bottom-1.5 start-2 end-2 text-[9px] font-bold tracking-widest text-white uppercase truncate">
                              {t(
                                smartFamilyStyle(
                                  playlist ? smartPlaylistKind(playlist) : null,
                                ).labelKey,
                              )}
                            </div>
                          </>
                        )}
                      </>
                    ) : (
                      <PlaylistIcon iconId={playlist.icon_id} size={72} />
                    )}
                  </div>
                {/* Dark ink in the light theme, white in the dark one — the
                  two palettes are not inverses of each other (see
                  usePlaylistAccent). The dark header only guarantees 3:1
                  behind this block, and the shadow is what carries the
                  small label and counts; the light one reaches 4.5:1 on
                  its own, where a shadow under dark text would only look
                  smudged. */}
                <div className="min-w-0 pb-1 dark:[text-shadow:0_1px_3px_rgb(0_0_0/0.35)]">
                  <div className="text-[10px] font-bold tracking-widest text-neutral-900/85 dark:text-white/85 uppercase mb-1">
                    {t("playlistView.badge")}
                  </div>
                  <h1
                      title={playlist.name}
                      className="text-[clamp(1.75rem,6.5cqi,3.75rem)] leading-tight font-extrabold mb-3 break-words line-clamp-3 text-neutral-900 dark:text-white"
                    >
                      {playlist.name}
                    </h1>
                  {playlist.description && (
                    <p className="text-sm text-neutral-900/85 dark:text-white/85 mb-2 line-clamp-2">
                      {playlist.description}
                    </p>
                  )}
                  {<SmartRuleSummary playlist={playlist} />}
                  <div className="flex flex-wrap items-center gap-x-2 gap-y-1 text-sm text-neutral-900/85 dark:text-white/85">
                    <Music2 size={16} />
                    <span>
                      {t("playlistView.trackCount", {
                        count: playlist.track_count,
                      })}
                    </span>
                    {placeholders.length > 0 && (
                      <>
                        <span>·</span>
                        <span>
                          {t("playlistView.placeholder.count", {
                            count: placeholders.length,
                          })}
                        </span>
                      </>
                    )}
                    <span>·</span>
                    <span>{totalDurationLabel}</span>



                  </div>
                </div>
              </div>
            </div>

            <div className="flex flex-wrap items-center gap-3 shrink-0 pb-1">
              {/* `rounded-full`, not `rounded-xl`: the Liquid skin repaints
                  every `rounded-xl`/`2xl`/`3xl` box inside `main` as
                  translucent glass, which stripped this button of its own
                  colour and left white text sitting on the header — fine
                  over a dark one, unreadable once the light header became
                  a pale tint. A full round is outside that rule, so the
                  button keeps its ground on every skin, and it is the
                  shape Liquid was forcing on it anyway. */}
              <button
                type="button"
                onClick={handlePlayAll}
                disabled={tracks.length === 0}
                className={`text-white px-4 py-2.5 rounded-full text-sm font-semibold flex items-center space-x-2 transition-colors shadow-sm ${color.button} disabled:opacity-50 disabled:cursor-not-allowed`}
              >
                <Play size={16} className="fill-current" />
                <span>{t("playlistView.actions.play")}</span>
              </button>

              <div className="flex items-center space-x-1 p-1 rounded-xl border border-neutral-900/15 bg-white shadow-sm dark:border-white/20 dark:bg-zinc-800/50">
                {/* Shuffle is a mode of the local queue; the remote one has
                    none. Hidden rather than disabled — a control that can
                    never be enabled reads as a broken page. */}
                <Tooltip label={t("playlistView.actions.shuffle")}>
                    <button
                      type="button"
                      onClick={handleShufflePlay}
                      disabled={tracks.length === 0}
                      aria-label={t("playlistView.actions.shuffle")}
                      className={`p-2 rounded-lg transition-colors ${headerControl} disabled:opacity-50 disabled:cursor-not-allowed`}
                    >
                      <Shuffle size={18} />
                    </button>
                  </Tooltip>

                {(playlist?.is_smart ?? 0) === 1 && (
                  <Tooltip label={t("playlistView.actions.keepAsPlaylist")}>
                    <button
                      type="button"
                      onClick={() => setIsKeepOpen(true)}
                      disabled={tracks.length === 0}
                      aria-label={t("playlistView.actions.keepAsPlaylist")}
                      className={`p-2 rounded-lg transition-colors ${headerControl} disabled:opacity-50 disabled:cursor-not-allowed`}
                    >
                      <CopyPlus size={18} />
                    </button>
                  </Tooltip>
                )}

                {/* The twin's own affordance: append tracks picked from a
                    live search of the server's catalogue. The local side
                    adds tracks from the library instead. */}


                {/* Keep every track on this disk. Absent once they all are:
                    a control whose only outcome is "nothing to do" is noise,
                    and the settings card is where copies are reviewed and
                    dropped. */}


                {/* A server playlist has a name and a comment and nothing
                    else the modal edits — no colour, no icon, no cover —
                    so it renames in place instead. */}
                <Tooltip label={t("playlistView.actions.edit")}>
                    <button
                      type="button"
                      onClick={() => setIsEditOpen(true)}
                      aria-label={t("playlistView.actions.edit")}
                      className={`p-2 rounded-lg transition-colors ${headerControl}`}
                    >
                      <Edit2 size={18} />
                    </button>
                  </Tooltip>

                {/* An M3U is a list of file paths; a server track has none. */}
                <Tooltip label={t("playlistView.actions.exportM3u")}>
                    <button
                      type="button"
                      onClick={handleExportM3u}
                      disabled={tracks.length === 0}
                      aria-label={t("playlistView.actions.exportM3u")}
                      className={`p-2 rounded-lg transition-colors ${headerControl} disabled:opacity-50 disabled:cursor-not-allowed`}
                    >
                      <Download size={18} />
                    </button>
                  </Tooltip>

                <Tooltip label={t("nowPlaying.share.open")}>
                  <ShareImageButton
                    fileStem={playlist.name}
                    className={`p-2 rounded-lg transition-colors ${headerControl} disabled:opacity-50 disabled:cursor-not-allowed`}
                    buildCard={async () =>
                      renderCollectionCard({
                        shape: "square",
                        imageSrc: coverUrl,
                        // A playlist with no cover of its own is shown by
                        // what is in it: the first four distinct covers.
                        collageSrcs: await shareCollageSrcs(),
                        title: playlist.name,
                        subtitle: `${t("playlistView.trackCount", {
                          count: playlist.track_count,
                        })} · ${totalDurationLabel}`,
                        // In the order on screen, sort included.
                        rows: displayTracks.map((tr) => ({
                          title: tr.title,
                          subtitle: tr.artist_name,
                        })),
                        labels: {
                          eyebrow: t("playlistView.badge"),
                          footer: t("nowPlaying.share.footer", {
                            app: "Keepraw Music",
                          }),
                        },
                      })
                    }
                  />
                </Tooltip>

                <Tooltip
                  label={
                    confirmDelete
                      ? t("playlistView.actions.deleteConfirm")
                      : t("playlistView.actions.delete")
                  }
                >
                  <button
                    type="button"
                    onClick={handleDeleteClick}
                    disabled={isDeleting}
                    aria-label={t("playlistView.actions.delete")}
                    className={`p-2 rounded-lg transition-colors disabled:opacity-50 disabled:cursor-not-allowed ${
                      confirmDelete
                        ? "bg-red-500 text-white hover:bg-red-600"
                        : `${headerControl} hover:text-red-600 dark:hover:text-red-400`
                    }`}
                  >
                    <Trash2 size={18} />
                  </button>
                </Tooltip>
              </div>
            </div>
          </div>
        );
      })()}

      {/* Sort selector. The dropdown is omitted on empty playlists to
          keep the empty-state visually clean. Only mounted once the
          per-playlist sort memory has finished hydrating so the active
          option doesn't flash from "Custom" to the persisted value on
          first paint. */}
      {tracks.length + placeholders.length > 0 && playlistSort.isLoaded && (
        <div className="flex items-center justify-end -mt-4">
          <PlaylistSortMenu
            current={sortMode}
            modes={sortModes}
            onChange={setSortMode}
            t={t}
          />
        </div>
      )}

      {/* Tracks list */}
      {tracks.length === 0 && isLoading ? (
        <PlaylistSkeleton t={t} />
      ) : tracks.length + placeholders.length > 0 ? (
        <PlaylistTrackTable
          tracks={displayTracks}
          placeholders={placeholders}
          interleavePlaceholders={isCustomOrder}
          placeholderLabels={placeholderLabels}
          onRemovePlaceholder={handleRemovePlaceholder}
          isLoading={isLoading}

          showRating={ratingColumn}
          currentTrackId={currentTrack?.id ?? null}

          isPlaying={isPlaying}
          onPlayTrack={handlePlayRow}
          likedIds={likedIds}
          onToggleLike={handleToggleLike}
          onNavigateToAlbum={onNavigateToAlbum}
          onNavigateToArtist={onNavigateToArtist}


          unknownLabel={unknownLabel}
          headerLabels={headerLabels}
          likeLabel={likeLabel}
          unlikeLabel={unlikeLabel}
          reorderLabel={reorderLabel}
          onContextMenuRow={onContextMenuRow}
          onRowMenuKey={onRowMenuKey}
          onReorder={handleReorder}


          isSelected={selection.isSelected}
          selectionActive={selection.checkboxMode}
          onToggleSelect={selection.toggleOne}
          onRowSelect={handleRowSelect}
          dragEnabled={isCustomOrder}
        />
      ) : (
        <EmptyState
          icon={<Music2 size={40} />}
          title={t("playlistView.emptyTitle")}
          description={t(
            "playlistView.emptyDescription",
          )}
          className="py-20"
        />
      )}

      {/* Both modals write through a rowid — the edit one against this
          playlist, the create one against the local library. Mounted only
          on the local side: with the remote sentinel in `playlist.id` they
          would be addressing row -1. */}
      <CreatePlaylistModal
        isOpen={isEditOpen}
        onClose={() => setIsEditOpen(false)}
        existing={playlist}
        onCreate={handleEditSubmit}
        onCoverChanged={async () => {
          // Cover backend command already wrote the new hash; pull the
          // fresh row so `cover_path` updates without waiting for the
          // next user navigation, AND refresh PlaylistContext so the
          // sidebar tile re-renders (it reads from the context, not
          // from this view's local state).
          //
          // Decoupled on purpose: a context-refresh failure must not
          // block the local-state update. `PlaylistContext.refresh`
          // swallows its own errors (logs to console), so the bare
          // fire-and-forget is safe.
          if (playlistId == null) return;
          void refreshPlaylists();
          try {
            const fresh = await getPlaylist(playlistId);
            setPlaylist(fresh);
          } catch (err) {
            console.error("[PlaylistView] refresh after cover change", err);
          }
        }}
      />

      <CreatePlaylistModal
        isOpen={isKeepOpen}
        onClose={() => setIsKeepOpen(false)}
        initialName={playlist?.name ?? ""}
        // Distinct ids: the add skips a track the copy already holds.
        incomingTrackCount={
          isKeepOpen ? new Set(keptMixTrackIds(displayTracks)).size : undefined
        }
        onCreate={async (data) => {
          // Read before the create, at the moment the preview's count
          // was taken: the mix may be rebuilt while it runs.
          const ids = keptMixTrackIds(displayTracksRef.current);
          const created = await createFromModal(data);
          if (created?.id != null && ids.length > 0) {
            try {
              await addTracksToPlaylist(created.id, ids);
            } catch (err) {
              // The playlist exists; returning it keeps the modal from
              // offering a retry that would create a duplicate.
              console.error("[PlaylistView] keep mix tracks failed", err);
            }
          }
          return created;
        }}
      />

      {trackContextMenu.render()}

      {playlistId != null && (
        <SelectionActionBar
          trackIds={[...selection.selectedIds]}
          context={{ type: "playlist", playlistId }}
          onClear={selection.clear}
          onAfterRemoveFromPlaylist={(removedIds) => {
            const removed = new Set(removedIds);
            setTracks((prev) => prev.filter((t) => !removed.has(t.id)));
            // The placeholders beside them moved on the backend.
            if (playlistId != null) reloadPlaceholders(playlistId);
          }}
        />
      )}
    </div>
  );
}
