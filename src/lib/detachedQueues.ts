import { playerExternalJump, playerGetExternalQueue } from "./tauri/player";

/**
 * The queues that live in memory on the backend rather than in the local
 * `queue_item` table: the remote play queue (RFC-005), the files played
 * without importing them, and a channel's episodes. Same shape, so one view renders either;
 * each is read and jumped through its own commands.
 */
export type ExternalPlayQueue = NonNullable<Awaited<ReturnType<typeof playerGetExternalQueue>>>;

export const DETACHED_QUEUES = {
  file: { read: playerGetExternalQueue, jump: playerExternalJump },
} satisfies Record<
  string,
  {
    read: () => Promise<ExternalPlayQueue | null>;
    jump: (index: number) => Promise<void>;
  }
>;
