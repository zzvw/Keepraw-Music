import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { Minus, Square, Copy, X } from "lucide-react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { openCaptionSystemMenu } from "../../lib/tauri/preferences";

const IS_WINDOWS = typeof navigator !== "undefined" && /windows/i.test(navigator.userAgent);

export function AppTitleBar({ uiZoom }: { uiZoom: number }) {
  const { t } = useTranslation();
  const [maximized, setMaximized] = useState(false);
  const [[maximizeHovered, maximizePressed], setMaximizePointer] = useState([false, false]);

  useEffect(() => {
    if (!IS_WINDOWS) return;
    const subscription = getCurrentWindow().listen<[boolean, boolean]>(
      "window:caption-maximize",
      ({ payload }) => setMaximizePointer(payload),
    );
    subscription.catch((err) => console.error("[AppTitleBar] caption listener failed", err));
    return () => void subscription.then((unlisten) => unlisten(), () => undefined);
  }, []);

  // The middle button changes meaning with the window's state, so it has
  // to follow a maximise that did not come from here either — a double
  // click on the strip, a keyboard shortcut, the window manager's own
  // controls.
  useEffect(() => {
    const appWindow = getCurrentWindow();
    let unlisten: (() => void) | null = null;
    let cancelled = false;

    appWindow
      .isMaximized()
      .then((value) => {
        if (!cancelled) setMaximized(value);
      })
      .catch(() => undefined);

    appWindow
      .onResized(() => {
        appWindow
          .isMaximized()
          .then((value) => {
            if (!cancelled) setMaximized(value);
          })
          .catch(() => undefined);
      })
      .then((un) => {
        if (cancelled) un();
        else unlisten = un;
      })
      .catch((err) => console.error("[AppTitleBar] onResized failed", err));

    return () => {
      cancelled = true;
      unlisten?.();
    };
  }, []);

  const run = (action: "minimize" | "toggleMaximize" | "close") => () => {
    const appWindow = getCurrentWindow();
    const done =
      action === "minimize"
        ? appWindow.minimize()
        : action === "toggleMaximize"
          ? appWindow.toggleMaximize()
          : appWindow.close();
    done.catch((err) => console.error(`[AppTitleBar] ${action} failed`, err));
  };

  return (
    <div
      className="flex h-8 shrink-0 items-stretch border-b border-zinc-200/70 bg-transparent text-zinc-500 select-none dark:border-zinc-800/70 dark:text-zinc-400"
      style={IS_WINDOWS ? { zoom: 1 / uiZoom } : undefined}
    >
      <div
        data-tauri-drag-region
        onMouseDown={(e) => {
          if (IS_WINDOWS || e.button !== 0) return;
          // A double click is the window manager's maximise gesture, and
          // starting a drag would swallow it.
          if (e.detail > 1) return;
          getCurrentWindow()
            .startDragging()
            .catch((err) =>
              console.error("[AppTitleBar] startDragging failed", err),
            );
        }}
        onDoubleClick={IS_WINDOWS ? undefined : run("toggleMaximize")}
        onContextMenu={
          IS_WINDOWS
            ? (event) => {
                if (event.button !== 2) return;
                event.preventDefault();
                openCaptionSystemMenu().catch((err) =>
                  console.error("[AppTitleBar] system menu failed", err),
                );
              }
            : undefined
        }
        className="flex flex-1 items-center px-3 text-xs font-medium tracking-wide"
      >
        <span className="pointer-events-none">Keepraw Music</span>
      </div>
      <div className="flex items-stretch">
        <TitleBarButton onClick={run("minimize")} label={t("window.minimize")}>
          <Minus size={14} />
        </TitleBarButton>
        <TitleBarButton
          onClick={run("toggleMaximize")}
          label={maximized ? t("window.restore") : t("window.maximize")}
          nativeHover={maximizeHovered}
          nativePressed={maximizePressed}
        >
          {maximized ? <Copy size={12} /> : <Square size={12} />}
        </TitleBarButton>
        <TitleBarButton onClick={run("close")} label={t("common.close")} danger>
          <X size={14} />
        </TitleBarButton>
      </div>
    </div>
  );
}

function TitleBarButton({
  onClick,
  label,
  danger = false,
  nativeHover = false,
  nativePressed = false,
  children,
}: {
  onClick: () => void;
  label: string;
  /** Close gets the red hover every desktop gives it. */
  danger?: boolean;
  nativeHover?: boolean;
  nativePressed?: boolean;
  children: React.ReactNode;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      aria-label={label}
      title={label}
      data-native-hover={nativeHover || undefined}
      data-native-pressed={nativePressed || undefined}
      className={`flex w-11 items-center justify-center motion-safe:transition-colors focus:outline-none focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-emerald-500 ${
        danger
          ? "[&:hover]:bg-red-600 [&:hover]:text-white [&:active]:bg-red-700"
          : "hover:bg-zinc-200 hover:text-zinc-900 dark:hover:bg-zinc-800 dark:hover:text-white data-[native-hover]:bg-zinc-200 dark:data-[native-hover]:bg-zinc-800 active:bg-zinc-300 dark:active:bg-zinc-700 data-[native-pressed]:bg-zinc-300 dark:data-[native-pressed]:bg-zinc-700"
      }`}
    >
      {children}
    </button>
  );
}
