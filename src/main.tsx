import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import { ReadySignal } from "./components/common/ReadySignal";
import "./app.css";
// Its listeners mark pointer focus, which `app.css` keeps ringless.
import "./lib/inputModality";
// Its listener keeps the webview's own menu out of everything but text fields.
import "./lib/nativeContextMenu";
import { i18nReady } from "./i18n";
import { markBundleReady, markI18nReady } from "./lib/startupTiming";
import { playerSetClipOpen } from "./lib/tauri/clip";

// First statement that runs once the entry module is executing: the
// document and every static import above are in (#626).
markBundleReady();

// A reload closes any previously active music video.
void playerSetClipOpen(false).catch((err) =>
  console.error("[main] reset clip flag failed", err),
);

// ReadySignal allows the native side to reveal the main window after commit.
i18nReady
  .catch((err) => {
    console.error("[i18n] initialization failed", err);
  })
  .finally(() => {
    // Nothing can commit before this resolves, so it is the second half of
    // the split (#626).
    markI18nReady();
    const root = ReactDOM.createRoot(
      document.getElementById("root") as HTMLElement,
    );
    root.render(
      <React.StrictMode>
        <ReadySignal>
          <App />
        </ReadySignal>
      </React.StrictMode>,
    );
  });
