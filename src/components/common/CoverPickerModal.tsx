import { ImageIcon, FolderOpen } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { useModalA11y } from "../../hooks/useModalA11y";
import { SIDEBAR_PINS_EVENT } from "../../hooks/useSidebarPins";
import { AnimatedModalContent, AnimatedModalShell } from "./AnimatedModalShell";
import { setAlbumArtworkFromFile } from "../../lib/tauri/deezer";
import { pickFile } from "../../lib/tauri/dialog";
import { backendErrorText } from "../../lib/backendError";

interface CoverPickerModalProps {
  albumId: number;
  isOpen: boolean;
  onClose: () => void;
  onSuccess: () => void;
}


export function CoverPickerModal({
  albumId,
  isOpen,
  onClose,
  onSuccess,
}: CoverPickerModalProps) {
  const { t } = useTranslation();
  const [isApplying, setIsApplying] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const dialogRef = useModalA11y<HTMLDivElement>(isOpen, onClose);
  const sessionRef = useRef(0);
  useEffect(() => { sessionRef.current += 1; }, [isOpen, albumId]);
  const handlePickFile = async () => {
    if (isApplying) return;
    const session = sessionRef.current;
    try {
      const path = await pickFile(
        ["jpg", "jpeg", "png", "webp"],
        t("library.changeCover"),
      );
      if (session !== sessionRef.current) return;
      if (!path) return;
      setIsApplying(true);
      setError(null);
      await setAlbumArtworkFromFile(albumId, path);
      // The cover is written whatever became of the dialog meanwhile, and
      // a pinned album shows it in the sidebar too.
      window.dispatchEvent(new CustomEvent(SIDEBAR_PINS_EVENT));
      if (session !== sessionRef.current) return;
      onSuccess();
      onClose();
    } catch (err) {
      if (session !== sessionRef.current) return;
      console.error("[CoverPickerModal] set file cover failed", err);
      setError(backendErrorText(err, t));
    } finally {
      if (session === sessionRef.current) {
        setIsApplying(false);
      }
    }
  };

  return (
    <AnimatedModalShell isOpen={isOpen} onBackdropClick={onClose}>
      <AnimatedModalContent
        ref={dialogRef}
        role="dialog"
        aria-modal="true"
        aria-labelledby="cover-picker-title"
        className="relative w-full max-w-2xl rounded-3xl border border-zinc-200 bg-white p-6 shadow-2xl dark:border-zinc-800 dark:bg-surface-dark-elevated max-h-[90vh] overflow-hidden flex flex-col"
      >
        <h2
          id="cover-picker-title"
          className="text-lg font-bold text-zinc-900 dark:text-white mb-4"
        >
          {t("library.changeCover")}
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

        <div className="mt-4 flex items-center justify-end pt-3 border-t border-zinc-100 dark:border-zinc-800">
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
