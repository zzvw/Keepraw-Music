import { useState } from "react";
import { useTranslation } from "react-i18next";
import {
  FolderOpen,
  ImageIcon,
  Trash2,
} from "lucide-react";
import { useModalA11y } from "../../hooks/useModalA11y";
import { AnimatedModalContent, AnimatedModalShell } from "./AnimatedModalShell";
import { clearArtistArtwork, setArtistArtworkFromFile } from "../../lib/tauri/deezer";
import { pickFile } from "../../lib/tauri/dialog";
import { backendErrorText } from "../../lib/backendError";

interface ArtistImagePickerModalProps {
  artistId: number;
  /** Whether the artist currently has a non-null artwork_id. Drives the
   *  visibility of the "remove image" action. */
  hasArtwork: boolean;
  isOpen: boolean;
  onClose: () => void;
  onSuccess: () => void;
}


export function ArtistImagePickerModal({
  artistId,
  hasArtwork,
  isOpen,
  onClose,
  onSuccess,
}: ArtistImagePickerModalProps) {
  const { t } = useTranslation();
  const [isApplying, setIsApplying] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const dialogRef = useModalA11y<HTMLDivElement>(isOpen, onClose);
  const handlePickFile = async () => {
    if (isApplying) return;
    try {
      const path = await pickFile(
        ["jpg", "jpeg", "png", "webp"],
        t("artistImagePicker.title"),
      );
      if (!path) return;
      setIsApplying(true);
      setError(null);
      await setArtistArtworkFromFile(artistId, path);
      onSuccess();
      onClose();
    } catch (err) {
      console.error("[ArtistImagePickerModal] set file image failed", err);
      setError(backendErrorText(err, t));
    } finally {
      setIsApplying(false);
    }
  };

  const handleClear = async () => {
    if (isApplying) return;
    setIsApplying(true);
    setError(null);
    try {
      await clearArtistArtwork(artistId);
      onSuccess();
      onClose();
    } catch (err) {
      console.error("[ArtistImagePickerModal] clear image failed", err);
      setError(backendErrorText(err, t));
    } finally {
      setIsApplying(false);
    }
  };

  return (
    <AnimatedModalShell isOpen={isOpen} onBackdropClick={onClose}>
      <AnimatedModalContent
        ref={dialogRef}
        role="dialog"
        aria-modal="true"
        aria-labelledby="artist-image-picker-title"
        className="relative w-full max-w-2xl rounded-3xl border border-zinc-200 bg-white p-6 shadow-2xl dark:border-zinc-800 dark:bg-surface-dark-elevated max-h-[90vh] overflow-hidden flex flex-col"
      >
        <h2
          id="artist-image-picker-title"
          className="text-lg font-bold text-zinc-900 dark:text-white mb-4"
        >
          {t("artistImagePicker.title")}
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
          </div>

        <div className="mt-4 flex items-center justify-between pt-3 border-t border-zinc-100 dark:border-zinc-800">
          {hasArtwork ? (
            <button
              type="button"
              onClick={handleClear}
              disabled={isApplying}
              className="px-4 py-2 rounded-xl text-sm font-medium text-red-500 hover:bg-red-50 dark:hover:bg-red-950/30 transition-colors flex items-center space-x-2 disabled:opacity-50"
            >
              <Trash2 size={14} />
              <span>{t("artistImagePicker.removeAction")}</span>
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
