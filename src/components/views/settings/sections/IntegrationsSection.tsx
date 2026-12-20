import type { Dispatch, SetStateAction } from "react";
import type { Profile } from "../../../../lib/tauri/profile";
import type { LastfmStatus } from "../../../../lib/tauri/integration";
import { useTranslation } from "react-i18next";
import { ListenBrainzCard } from "../ListenBrainzCard";
import { SettingsCategoryHeader } from "../SettingsCategoryHeader";
import { SettingsGroup } from "../SettingsGroup";
import { ToggleSwitch } from "../ToggleSwitch";
import {
  Eye,
  EyeOff,
  Radio,
  WifiOff,
} from "lucide-react";

interface IntegrationsSectionProps {
  activeProfile: Profile | null;
  handleLastfmLogin: () => Promise<void>;
  handleLastfmLogout: () => Promise<void>;
  handleSaveLastfmKey: () => Promise<void>;
  handleToggleOfflineMode: () => void;
  lastfmKey: string;
  lastfmKeyVisible: boolean;
  lastfmLoggingIn: boolean;
  lastfmLoginError: string | null;
  lastfmPassword: string;
  lastfmSaved: boolean;
  lastfmSaving: boolean;
  lastfmSecret: string;
  lastfmSecretVisible: boolean;
  lastfmStatus: LastfmStatus | null;
  lastfmUsername: string;
  offlineMode: boolean;
  setLastfmKey: Dispatch<SetStateAction<string>>;
  setLastfmKeyVisible: Dispatch<SetStateAction<boolean>>;
  setLastfmLoginError: Dispatch<SetStateAction<string | null>>;
  setLastfmPassword: Dispatch<SetStateAction<string>>;
  setLastfmSaved: Dispatch<SetStateAction<boolean>>;
  setLastfmSecret: Dispatch<SetStateAction<string>>;
  setLastfmSecretVisible: Dispatch<SetStateAction<boolean>>;
  setLastfmUsername: Dispatch<SetStateAction<string>>;
  targetGroup: string | null;
}

export function IntegrationsSection({
  activeProfile,
  handleLastfmLogin,
  handleLastfmLogout,
  handleSaveLastfmKey,
  handleToggleOfflineMode,
  lastfmKey,
  lastfmKeyVisible,
  lastfmLoggingIn,
  lastfmLoginError,
  lastfmPassword,
  lastfmSaved,
  lastfmSaving,
  lastfmSecret,
  lastfmSecretVisible,
  lastfmStatus,
  lastfmUsername,
  offlineMode,
  setLastfmKey,
  setLastfmKeyVisible,
  setLastfmLoginError,
  setLastfmPassword,
  setLastfmSaved,
  setLastfmSecret,
  setLastfmSecretVisible,
  setLastfmUsername,
  targetGroup,
}: IntegrationsSectionProps) {
  const { t } = useTranslation();
  return (
    <section
      aria-labelledby="settings-heading-integrations"
      className="settings-category"
    >
      <SettingsCategoryHeader category="integrations" />
      <SettingsGroup id="connectivity" reveal={targetGroup === "connectivity"}>
        <div className="settings-row flex items-center justify-between">
          <div className="flex items-center space-x-4">
            <WifiOff
              size={16}
              className="settings-row-icon"
              aria-hidden="true"
            />
            <div>
              <div className="text-sm font-medium text-zinc-900 dark:text-white">
                {t("settings.offlineMode.title")}
              </div>
              <div className="text-xs settings-description">
                {t("settings.offlineMode.subtitle")}
              </div>
            </div>
          </div>
          <ToggleSwitch
            enabled={offlineMode}
            onToggle={handleToggleOfflineMode}
            label={t("settings.offlineMode.title")}
          />
        </div>
      </SettingsGroup>
      <SettingsGroup id="services" reveal={targetGroup === "services"}>
        <div className="settings-block">
          <div className="flex items-start space-x-4">
            <Radio size={16} className="settings-row-icon" aria-hidden="true" />
            <div className="flex-1 min-w-0">
              <div className="text-sm font-medium text-zinc-900 dark:text-white">
                {t("settings.integrations.lastfm.title")}
              </div>
              <div className="text-xs mb-3 settings-description">
                {t("settings.integrations.lastfm.subtitle")}
              </div>

              {/* API key */}
              <div className="flex items-center space-x-2 mb-2">
                <div className="relative flex-1">
                  <input
                    type={lastfmKeyVisible ? "text" : "password"}
                    value={lastfmKey}
                    onChange={(e) => {
                      setLastfmKey(e.target.value);
                      setLastfmSaved(false);
                    }}
                    placeholder={t("settings.integrations.lastfm.placeholder")}
                    spellCheck={false}
                    autoComplete="off"
                    className="w-full pe-10 ps-3 py-2 rounded-xl text-sm bg-white border border-zinc-200 text-zinc-800 placeholder-zinc-400 focus:outline-none focus:border-emerald-500 dark:bg-zinc-800 dark:border-zinc-700 dark:text-zinc-100 dark:placeholder-zinc-500"
                  />
                  <button
                    type="button"
                    onClick={() => setLastfmKeyVisible((v) => !v)}
                    aria-label={
                      lastfmKeyVisible
                        ? t("settings.integrations.lastfm.hide")
                        : t("settings.integrations.lastfm.show")
                    }
                    className="absolute inset-y-0 end-0 px-3 flex items-center text-zinc-400 hover:text-zinc-700 dark:hover:text-zinc-200"
                  >
                    {lastfmKeyVisible ? (
                      <EyeOff size={16} />
                    ) : (
                      <Eye size={16} />
                    )}
                  </button>
                </div>
              </div>

              {/* API secret */}
              <div className="flex items-center space-x-2 mb-2">
                <div className="relative flex-1">
                  <input
                    type={lastfmSecretVisible ? "text" : "password"}
                    value={lastfmSecret}
                    onChange={(e) => {
                      setLastfmSecret(e.target.value);
                      setLastfmSaved(false);
                    }}
                    placeholder={t(
                      "settings.integrations.lastfm.secretPlaceholder",
                    )}
                    spellCheck={false}
                    autoComplete="off"
                    className="w-full pe-10 ps-3 py-2 rounded-xl text-sm bg-white border border-zinc-200 text-zinc-800 placeholder-zinc-400 focus:outline-none focus:border-emerald-500 dark:bg-zinc-800 dark:border-zinc-700 dark:text-zinc-100 dark:placeholder-zinc-500"
                  />
                  <button
                    type="button"
                    onClick={() => setLastfmSecretVisible((v) => !v)}
                    aria-label={
                      lastfmSecretVisible
                        ? t("settings.integrations.lastfm.hide")
                        : t("settings.integrations.lastfm.show")
                    }
                    className="absolute inset-y-0 end-0 px-3 flex items-center text-zinc-400 hover:text-zinc-700 dark:hover:text-zinc-200"
                  >
                    {lastfmSecretVisible ? (
                      <EyeOff size={16} />
                    ) : (
                      <Eye size={16} />
                    )}
                  </button>
                </div>
                <button
                  type="button"
                  onClick={handleSaveLastfmKey}
                  disabled={lastfmSaving}
                  className={`px-4 py-2 rounded-xl text-sm font-medium transition-colors disabled:opacity-50 ${
                    lastfmSaved
                      ? "bg-emerald-500 text-white"
                      : "border border-zinc-200 bg-white text-zinc-700 hover:bg-zinc-50 dark:border-zinc-700 dark:bg-zinc-800 dark:text-zinc-300 dark:hover:bg-zinc-700"
                  }`}
                >
                  {lastfmSaved
                    ? t("settings.integrations.lastfm.saved")
                    : t("settings.integrations.lastfm.save")}
                </button>
              </div>

              {/* Account login / status — only shown once API
                    credentials are present. The session stays per
                    profile so two profiles can scrobble to two
                    different Last.fm accounts. */}
              {lastfmStatus?.configured && (
                <div className="mt-3 pt-3 border-t border-zinc-100 dark:border-zinc-800">
                  {lastfmStatus.connected ? (
                    <div className="flex items-center justify-between">
                      <div className="text-xs">
                        <span className="text-zinc-500">
                          {t("settings.integrations.lastfm.connectedAs")}{" "}
                        </span>
                        <span className="font-medium text-emerald-500">
                          {lastfmStatus.username}
                        </span>
                      </div>
                      <button
                        type="button"
                        onClick={handleLastfmLogout}
                        className="px-3 py-1.5 rounded-lg text-xs font-medium border border-zinc-200 bg-white text-zinc-700 hover:bg-zinc-50 dark:border-zinc-700 dark:bg-zinc-800 dark:text-zinc-300 dark:hover:bg-zinc-700 transition-colors"
                      >
                        {t("settings.integrations.lastfm.disconnect")}
                      </button>
                    </div>
                  ) : (
                    <div className="space-y-2">
                      <div className="text-xs text-zinc-500">
                        {t("settings.integrations.lastfm.loginPrompt")}
                      </div>
                      <div className="flex items-center space-x-2">
                        <input
                          type="text"
                          value={lastfmUsername}
                          onChange={(e) => {
                            setLastfmUsername(e.target.value);
                            setLastfmLoginError(null);
                          }}
                          placeholder={t(
                            "settings.integrations.lastfm.usernamePlaceholder",
                          )}
                          autoComplete="username"
                          spellCheck={false}
                          className="flex-1 px-3 py-2 rounded-xl text-sm bg-white border border-zinc-200 text-zinc-800 placeholder-zinc-400 focus:outline-none focus:border-emerald-500 dark:bg-zinc-800 dark:border-zinc-700 dark:text-zinc-100 dark:placeholder-zinc-500"
                        />
                        <input
                          type="password"
                          value={lastfmPassword}
                          onChange={(e) => {
                            setLastfmPassword(e.target.value);
                            setLastfmLoginError(null);
                          }}
                          placeholder={t(
                            "settings.integrations.lastfm.passwordPlaceholder",
                          )}
                          autoComplete="current-password"
                          className="flex-1 px-3 py-2 rounded-xl text-sm bg-white border border-zinc-200 text-zinc-800 placeholder-zinc-400 focus:outline-none focus:border-emerald-500 dark:bg-zinc-800 dark:border-zinc-700 dark:text-zinc-100 dark:placeholder-zinc-500"
                        />
                        <button
                          type="button"
                          onClick={handleLastfmLogin}
                          disabled={
                            lastfmLoggingIn ||
                            !lastfmUsername.trim() ||
                            !lastfmPassword
                          }
                          className="px-4 py-2 rounded-xl text-sm font-medium bg-emerald-500 text-white hover:bg-emerald-600 disabled:opacity-50 disabled:cursor-not-allowed transition-colors"
                        >
                          {lastfmLoggingIn
                            ? t("settings.integrations.lastfm.connecting")
                            : t("settings.integrations.lastfm.connect")}
                        </button>
                      </div>
                      {lastfmLoginError && (
                        <div className="text-xs text-rose-500">
                          {lastfmLoginError}
                        </div>
                      )}
                    </div>
                  )}
                </div>
              )}
            </div>
          </div>
        </div>
        {/* Remounted per profile: the token is per profile, and
                    the last one's status, half-typed token or error must
                    not show under the next. */}
        <ListenBrainzCard key={activeProfile?.id ?? "none"} />
      </SettingsGroup>
    </section>
  );
}
