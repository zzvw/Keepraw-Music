import type { Dispatch, SetStateAction } from "react";
import type { Library } from "../../../../lib/tauri/library";
import { useTranslation } from "react-i18next";
import { SettingsCategoryHeader } from "../SettingsCategoryHeader";
import { SettingsGroup } from "../SettingsGroup";
import { ToggleSwitch } from "../ToggleSwitch";
import {
  ArrowDownAZ,
  Copy,
  ImageIcon,
  Loader2,
  RefreshCcw,
  ScanLine,
} from "lucide-react";

interface LibrarySectionProps {
  handleRescan: () => Promise<void>;
  handleRescanLocalArtistImages: () => Promise<void>;
  handleToggleIgnoreArticles: () => void;
  handleToggleScanOnStart: () => void;
  ignoreArticles: boolean;
  isRescanning: boolean;
  isRescanningLocalArtists: boolean;
  libraries: Library[];
  localArtistRescanStatus: string | null;
  savingIgnoreArticles: boolean;
  scanOnStart: boolean;
  setIsDuplicatesOpen: Dispatch<SetStateAction<boolean>>;
  targetGroup: string | null;
}

export function LibrarySection({
  handleRescan,
  handleRescanLocalArtistImages,
  handleToggleIgnoreArticles,
  handleToggleScanOnStart,
  ignoreArticles,
  isRescanning,
  isRescanningLocalArtists,
  libraries,
  localArtistRescanStatus,
  savingIgnoreArticles,
  scanOnStart,
  setIsDuplicatesOpen,
  targetGroup,
}: LibrarySectionProps) {
  const { t } = useTranslation();
  return (
    <section
      aria-labelledby="settings-heading-library"
      className="settings-category"
    >
      <SettingsCategoryHeader category="library" />
      <SettingsGroup id="scanning" reveal={targetGroup === "scanning"}>
        <div className="settings-row flex items-center justify-between">
          <div className="flex items-center space-x-4">
            <ScanLine
              size={16}
              className="settings-row-icon"
              aria-hidden="true"
            />
            <div>
              <div className="text-sm font-medium text-zinc-900 dark:text-white">
                {t("settings.scanOnStart.title")}
              </div>
              <div className="text-xs settings-description">
                {t("settings.scanOnStart.subtitle")}
              </div>
            </div>
          </div>
          <ToggleSwitch
            enabled={scanOnStart}
            onToggle={handleToggleScanOnStart}
            label={t("settings.scanOnStart.title")}
          />
        </div>
        <div className="settings-row flex items-center justify-between">
          <div className="flex items-center space-x-4">
            <ArrowDownAZ
              size={16}
              className="settings-row-icon"
              aria-hidden="true"
            />
            <div>
              <div className="text-sm font-medium text-zinc-900 dark:text-white">
                {t("settings.sortIgnoreArticles.title")}
              </div>
              <div className="text-xs settings-description">
                {t("settings.sortIgnoreArticles.subtitle")}
              </div>
            </div>
          </div>
          <ToggleSwitch
            enabled={ignoreArticles}
            onToggle={handleToggleIgnoreArticles}
            label={t("settings.sortIgnoreArticles.title")}
            disabled={savingIgnoreArticles}
          />
        </div>
        <div className="settings-row flex items-center justify-between">
          <div className="flex items-center space-x-4">
            <RefreshCcw
              size={16}
              className="settings-row-icon"
              aria-hidden="true"
            />
            <div>
              <div className="text-sm font-medium text-zinc-900 dark:text-white">
                {t("settings.rescan.title")}
              </div>
              <div className="text-xs settings-description">
                {t("settings.rescan.subtitle")}
              </div>
            </div>
          </div>
          <button
            type="button"
            onClick={handleRescan}
            disabled={isRescanning || libraries.length === 0}
            className="flex items-center space-x-2 px-4 py-2 rounded-xl border border-zinc-200 bg-white text-sm font-medium text-zinc-700 hover:bg-zinc-50 dark:border-zinc-700 dark:bg-zinc-800 dark:text-zinc-300 dark:hover:bg-zinc-700 transition-colors focus:outline-none focus-visible:ring-2 focus-visible:ring-emerald-500 disabled:opacity-50 disabled:cursor-not-allowed"
          >
            {isRescanning ? (
              <Loader2 size={14} className="animate-spin" aria-hidden="true" />
            ) : (
              <RefreshCcw size={14} aria-hidden="true" />
            )}
            <span>{t("settings.rescan.action")}</span>
          </button>
        </div>
        <div className="settings-row flex items-center justify-between">
          <div className="flex items-center space-x-4">
            <Copy size={16} className="settings-row-icon" aria-hidden="true" />
            <div>
              <div className="text-sm font-medium text-zinc-900 dark:text-white">
                {t("settings.duplicates.title")}
              </div>
              <div className="text-xs settings-description">
                {t("settings.duplicates.subtitle")}
              </div>
            </div>
          </div>
          <button
            type="button"
            onClick={() => setIsDuplicatesOpen(true)}
            className="flex items-center space-x-2 px-4 py-2 rounded-xl border border-zinc-200 bg-white text-sm font-medium text-zinc-700 hover:bg-zinc-50 dark:border-zinc-700 dark:bg-zinc-800 dark:text-zinc-300 dark:hover:bg-zinc-700 transition-colors focus:outline-none focus-visible:ring-2 focus-visible:ring-emerald-500"
          >
            <Copy size={14} aria-hidden="true" />
            <span>{t("settings.duplicates.action")}</span>
          </button>
        </div>
      </SettingsGroup>
      <SettingsGroup id="artwork" reveal={targetGroup === "artwork"}>
        <div className="settings-row flex items-center justify-between">
          <div className="flex items-center space-x-4 flex-1 min-w-0">
            <ImageIcon
              size={16}
              className="settings-row-icon"
              aria-hidden="true"
            />
            <div className="min-w-0">
              <div className="text-sm font-medium text-zinc-900 dark:text-white">
                {t("settings.localArtistImages.title")}
              </div>
              <div className="text-xs settings-description">
                {localArtistRescanStatus ??
                  t("settings.localArtistImages.subtitle")}
              </div>
            </div>
          </div>
          <button
            type="button"
            onClick={handleRescanLocalArtistImages}
            disabled={isRescanningLocalArtists}
            className="flex items-center space-x-2 px-4 py-2 rounded-xl border border-zinc-200 bg-white text-sm font-medium text-zinc-700 hover:bg-zinc-50 dark:border-zinc-700 dark:bg-zinc-800 dark:text-zinc-300 dark:hover:bg-zinc-700 transition-colors focus:outline-none focus-visible:ring-2 focus-visible:ring-emerald-500 disabled:opacity-50 disabled:cursor-not-allowed"
          >
            <ImageIcon
              size={14}
              aria-hidden="true"
              className={isRescanningLocalArtists ? "animate-pulse" : ""}
            />
            <span>{t("settings.localArtistImages.action")}</span>
          </button>
        </div>
      </SettingsGroup>
    </section>
  );
}
