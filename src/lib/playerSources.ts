import type { Track } from "./tauri/track";

/**
 * A file the user opened without importing it. It plays under the same
 * negative sentinel id, and is the one such source with a `file_path`
 * (`radioMetadataToTrack` leaves it empty for radio and remote tracks).
 * Like a remote track it is one entry of a queue that advances: Previous /
 * Next / Repeat stay on, Shuffle off.
 */
export function isFileTrack(track: Track | null): boolean {
  if (track === null) return false;
  return track.id < 0 && track.file_path !== "";
}

/**
 * Which queue in memory `track` belongs to ({@link DETACHED_QUEUES}), or `null`
 * when it is not one's: a library track, or radio, which has no queue.
 */
export function detachedQueueOf(track: Track | null): "file" | null {
  if (isFileTrack(track)) return "file";
  return null;
}

/** A playing track with no local library row. */
export function isStreamTrack(track: Track | null): boolean {
  return isFileTrack(track);
}
