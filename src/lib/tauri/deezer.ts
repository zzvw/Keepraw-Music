import { invoke } from "./invoke";

import { dropLibraryLists } from "../libraryListCache";

export async function setAlbumArtworkFromFile(
  albumId: number,
  filePath: string,
): Promise<void> {
  await invoke<void>("set_album_artwork_from_file", { albumId, filePath });
  dropLibraryLists("albums", "tracks", "years");
}

export function setArtistArtworkFromFile(
  artistId: number,
  filePath: string,
): Promise<void> {
  return invoke<void>("set_artist_artwork_from_file", { artistId, filePath });
}

export function clearArtistArtwork(artistId: number): Promise<void> {
  return invoke<void>("clear_artist_artwork", { artistId });
}

/** Use a local image file as the artist's backdrop. */
export function setArtistBackgroundFromFile(
  artistId: number,
  filePath: string,
): Promise<void> {
  return invoke<void>("set_artist_background_from_file", {
    artistId,
    filePath,
  });
}

/** Back to the automatic backdrop: the first fanart, or the blurred photo. */
export function clearArtistBackground(artistId: number): Promise<void> {
  return invoke<void>("clear_artist_background", { artistId });
}
