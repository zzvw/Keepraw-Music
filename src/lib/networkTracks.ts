const LOCATOR_PREFIX = "keepraw-net://";

/** Whether a stored path is on a share rather than on this machine. */
export function isNetworkPath(path: string | null | undefined): boolean {
  return path != null && path.startsWith(LOCATOR_PREFIX);
}
