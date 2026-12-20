import { invoke } from "./invoke";

export interface MotionArtwork {
  squareUrl: string;
  tallUrl: string | null;
}

export function fetchAlbumMotionArtwork(albumId: number): Promise<MotionArtwork | null> {
  return invoke<MotionArtwork | null>("fetch_album_motion_artwork", { albumId });
}

/**
 * Set an album's animated cover from a local mp4 file. Rejects non-mp4 files
 * (validated by magic bytes) and files above the backend's size cap.
 */
export function setAlbumMotionArtworkFromFile(
  albumId: number,
  filePath: string,
): Promise<void> {
  return invoke<void>("set_album_motion_artwork_from_file", {
    albumId,
    filePath,
  });
}

/**
 * Clear `albumId`'s manual motion cover, if any. A no-op when there was nothing to clear.
 */
export function clearAlbumMotionArtwork(albumId: number): Promise<void> {
  return invoke<void>("clear_album_motion_artwork", { albumId });
}

/** Whether `albumId` has a manual motion cover set (#766). */
export function hasManualAlbumMotionArtwork(albumId: number): Promise<boolean> {
  return invoke<boolean>("has_manual_album_motion_artwork", { albumId });
}

/** Delete every cached motion mp4. */
export async function clearMotionCache(): Promise<void> {
  return invoke<void>("clear_motion_cache");
}
