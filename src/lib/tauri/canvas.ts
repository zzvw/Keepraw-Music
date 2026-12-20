import { invoke } from "./invoke";

/** A track's looping Canvas clip (issue #442), resolved to a local absolute
 *  path the webview renders through `convertFileSrc`. Mirrors
 *  `commands::canvas::TrackCanvas` (camelCase). */
export interface TrackCanvas {
  localPath: string;
}

/**
 * Look up a track's Canvas clip, if one was set via
 * `setTrackCanvasFromFile`. Resolves `null` when the track has none —
 * callers render the static cover in that case.
 */
export function getTrackCanvas(trackId: number): Promise<TrackCanvas | null> {
  return invoke<TrackCanvas | null>("get_track_canvas", { trackId });
}

/**
 * Set a track's Canvas from a local mp4 file (issue #442), replacing any
 * previous one. Rejects non-mp4 files (validated by magic bytes) and files
 * above the backend's size cap.
 */
export function setTrackCanvasFromFile(
  trackId: number,
  filePath: string,
): Promise<void> {
  return invoke<void>("set_track_canvas_from_file", { trackId, filePath });
}

/**
 * Clear a track's Canvas, if any — the now-playing view falls back to the
 * static cover. A no-op when there was nothing to clear.
 */
export function clearTrackCanvas(trackId: number): Promise<void> {
  return invoke<void>("clear_track_canvas", { trackId });
}

/** Delete every cached Canvas mp4. */
export function clearCanvasCache(): Promise<void> {
  return invoke<void>("clear_canvas_cache");
}

/**
 * A resolved Canvas source is **remote** — a URL the webview `<video>` loads
 * directly — when it starts with `http(s)://`; otherwise it is a **local**
 * path that must go through `convertFileSrc`.
 *
 * Two things arrive as remote now: a plugin's URL (issue #473), and a
 * ticketed URL for a track playing from the bound server. They differ in
 * where they come from and in nothing the renderer cares about.
 *
 * Shared so the renderer (`CanvasStage`) and the manual-only picker check
 * (`ImmersiveView`) never drift on the local-vs-remote split.
 */
export function isRemoteCanvasUrl(source: string): boolean {
  return /^https?:\/\//i.test(source);
}

/**
 * Loopback base URL a local clip plays through on Linux, where WebKitGTK
 * cannot play the asset protocol; `null` on Windows and macOS, or when the
 * server could not start. Append `&path=<encoded absolute path>`.
 */
export function getLocalVideoBaseUrl(): Promise<string | null> {
  return invoke<string | null>("get_local_video_base_url");
}
