import { useCallback } from "react";
import { usePlaylist } from "./usePlaylist";
import type { Playlist } from "../lib/tauri/playlist";

/** What `CreatePlaylistModal` hands back on submit. */
export interface CreatePlaylistModalData {
  name: string;
  description: string;
  colorId: string;
  colorMode: "auto" | "manual";
  iconId: string;
}

export function useCreatePlaylistFromModal() {
  const { createPlaylist } = usePlaylist();
  return useCallback(
    async (data: CreatePlaylistModalData): Promise<Playlist> => {
      const created = await createPlaylist({
        name: data.name,
        description: data.description || null,
        color_id: data.colorId,
        color_mode: data.colorMode,
        icon_id: data.iconId,
      });
      return created;
    },
    [createPlaylist],
  );
}
