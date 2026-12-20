import { FolderOpen, ImageIcon, Trash2 } from "lucide-react";
import { useCallback, useState } from "react";
import { useTranslation } from "react-i18next";
import { useModalA11y } from "../../hooks/useModalA11y";
import { AnimatedModalContent, AnimatedModalShell } from "./AnimatedModalShell";
import { clearArtistBackground, setArtistBackgroundFromFile } from "../../lib/tauri/deezer";
import { pickFile } from "../../lib/tauri/dialog";
import { backendErrorText } from "../../lib/backendError";

interface ArtistBackdropPickerModalProps {
  artistId: number;
  /** Whether a backdrop was already chosen — drives the "remove" action,
   *  which means "back to the automatic one", not "no backdrop". */
  hasCustomBackground: boolean;
  isOpen: boolean;
  onClose: () => void;
  onSuccess: () => void;
}


/**
 * Choose the wide image behind the artist header — issue #693.
 *
 * The sibling of [`ArtistImagePickerModal`](./ArtistImagePickerModal.tsx),
 * which does the same for the round photo, and deliberately shaped like
 * it: two tabs, a remove action in the footer.
 *
 * What differs is the first tab. There is nothing to search: TheAudioDB
 * returns up to four fanarts for an artist in one lookup, and the app
 * used to paint whichever came first. They differ enormously in framing,
 * so the whole point is to see them side by side, in the aspect ratio
 * the hero will actually crop them to.
 */
export function ArtistBackdropPickerModal({
  artistId,
  hasCustomBackground,
  isOpen,
  onClose,
  onSuccess,
}: ArtistBackdropPickerModalProps) {
  const { t } = useTranslation();
  const [isApplying, setIsApplying] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const dialogRef = useModalA11y<HTMLDivElement>(isOpen, onClose);
  const apply = useCallback(
    async (action: () => Promise<void>, label: string) => {
      setIsApplying(true);
      setError(null);
      try {
        await action();
        onSuccess();
        onClose();
      } catch (err) {
        console.error(`[ArtistBackdropPicker] ${label} failed`, err);
        setError(backendErrorText(err, t));
      } finally {
        setIsApplying(false);
      }
    },
    [onClose, onSuccess, t],
  );

  const handlePickFile = useCallback(async () => {
    const path = await pickFile(["jpg", "jpeg", "png", "webp"]);
    if (!path) return;
    await apply(() => setArtistBackgroundFromFile(artistId, path), "file");
  }, [apply, artistId]);

  return (
    <AnimatedModalShell isOpen={isOpen} onBackdropClick={onClose}>
      <AnimatedModalContent
        ref={dialogRef}
        role="dialog"
        aria-modal="true"
        aria-labelledby="artist-backdrop-picker-title"
        className="relative w-full max-w-2xl rounded-3xl border border-zinc-200 bg-white p-6 shadow-2xl dark:border-zinc-800 dark:bg-surface-dark-elevated max-h-[90vh] overflow-hidden flex flex-col"
      >
        <h2
          id="artist-backdrop-picker-title"
          className="text-lg font-bold text-zinc-900 dark:text-white mb-4"
        >
          {t("artistBackdropPicker.title")}
        </h2>
        {error && <p role="alert" className="text-sm text-red-500">{error}</p>}
          <div className="flex flex-col items-center justify-center py-12 space-y-4">
            <div className="w-16 h-16 rounded-2xl bg-zinc-100 dark:bg-zinc-800 flex items-center justify-center text-zinc-400">
              <ImageIcon size={32} />
            </div>
            <button
              type="button"
              onClick={handlePickFile}
              disabled={isApplying}
              className="bg-emerald-500 hover:bg-emerald-600 text-white px-5 py-2.5 rounded-xl text-sm font-semibold flex items-center space-x-2 transition-colors shadow-sm disabled:opacity-50"
            >
              <FolderOpen size={16} />
              <span>{t("library.localFile")}</span>
            </button>
            <p className="text-xs text-zinc-400 text-center max-w-sm">
              {t("artistBackdropPicker.fileHint")}
            </p>
          </div>

        <div className="mt-4 flex items-center justify-between pt-3 border-t border-zinc-100 dark:border-zinc-800">
          {hasCustomBackground ? (
            <button
              type="button"
              onClick={() =>
                apply(() => clearArtistBackground(artistId), "clear")
              }
              disabled={isApplying}
              className="px-4 py-2 rounded-xl text-sm font-medium text-red-500 hover:bg-red-50 dark:hover:bg-red-950/30 transition-colors flex items-center space-x-2 disabled:opacity-50"
            >
              <Trash2 size={14} />
              <span>{t("artistBackdropPicker.removeAction")}</span>
            </button>
          ) : (
            <span />
          )}
          <button
            type="button"
            onClick={onClose}
            className="px-4 py-2 rounded-xl text-sm font-medium text-zinc-500 hover:text-zinc-800 dark:text-zinc-400 dark:hover:text-zinc-200 transition-colors"
          >
            {t("common.cancel")}
          </button>
        </div>
      </AnimatedModalContent>
    </AnimatedModalShell>
  );
}
