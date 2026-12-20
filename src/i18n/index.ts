import i18n from "i18next";
import { invoke } from "../lib/tauri/invoke";
import type {
  BackendModule,
  InitOptions,
  ReadCallback,
  ResourceLanguage,
  Services,
} from "i18next";
import { initReactI18next } from "react-i18next";
import LanguageDetector from "i18next-browser-languagedetector";

export interface SupportedLanguage {
  code: string;
  nativeLabel: string;
}

export const SUPPORTED_LANGUAGES: readonly SupportedLanguage[] = [
  { code: "en", nativeLabel: "English" },
  { code: "zh-CN", nativeLabel: "简体中文" },
];

const LOCAL_STORAGE_KEY = "keepraw-music-language";
const SUPPORTED_LANGUAGE_CODES = SUPPORTED_LANGUAGES.map((lang) => lang.code);
const localeLoaders: Record<string, () => Promise<{ default: ResourceLanguage }>> = {
  en: () => import("./locales/en.json"),
  "zh-CN": () => import("./locales/zh-CN.json"),
};

export function normalizeSupportedLanguageCode(code: string | undefined) {
  return /^zh(?:-|$)/i.test(code ?? "") ? "zh-CN" : "en";
}

function applyDocumentLanguage(code: string | undefined) {
  if (typeof document === "undefined") return;

  const normalizedCode = normalizeSupportedLanguageCode(code);
  document.documentElement.lang = normalizedCode;
  document.documentElement.dir = i18n.dir(normalizedCode);
}

function pushTaskbarLabels() {
  void invoke("set_taskbar_labels", {
    language: normalizeSupportedLanguageCode(
      i18n.resolvedLanguage ?? i18n.language,
    ),
    labels: {
      previous: i18n.t("player.controls.previous"),
      next: i18n.t("player.controls.next"),
      play: i18n.t("player.controls.play"),
      pause: i18n.t("player.controls.pause"),
    },
  }).catch(() => {});
}

const dynamicLocaleBackend: BackendModule = {
  type: "backend",
  init(
    _services: Services,
    _backendOptions: object,
    _i18nextOptions: InitOptions,
  ) {},
  read(language: string, _namespace: string, callback: ReadCallback) {
    const code = normalizeSupportedLanguageCode(language);
    const loadLocale = localeLoaders[code] ?? localeLoaders.en;

    loadLocale()
      .then((module) => callback(null, module.default))
      .catch((err: unknown) => {
        console.error(`[i18n] failed to load locale "${code}"`, err);
        callback(err instanceof Error ? err : String(err), null);
      });
  },
};

export const i18nReady = i18n
  .use(dynamicLocaleBackend)
  .use(LanguageDetector)
  .use(initReactI18next)
  .init({
    fallbackLng: "en",
    supportedLngs: SUPPORTED_LANGUAGE_CODES,
    load: "currentOnly",
    interpolation: {
      escapeValue: false,
    },
    react: {
      useSuspense: false,
    },
    detection: {
      order: ["localStorage", "navigator"],
      caches: ["localStorage"],
      lookupLocalStorage: LOCAL_STORAGE_KEY,
      convertDetectedLanguage: normalizeSupportedLanguageCode,
    },
  })
  .then(() => {
    applyDocumentLanguage(i18n.resolvedLanguage ?? i18n.language);
    pushTaskbarLabels();
  });

i18n.on("languageChanged", (code) => {
  applyDocumentLanguage(code);
  pushTaskbarLabels();
});

export default i18n;
