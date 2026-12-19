import { mount } from "svelte";

import "@fontsource-variable/inter";
import "./theme.css";
import "./scrollbars.css";
import "./media.css";
import "./motion.css";
import "./links.css";
import "./parts.css";
import "./values.css";

import App from "./components/layout/App.svelte";
import LockWarningToast from "./components/layout/LockWarningToast.svelte";
import ToastCard from "./components/layout/ToastCard.svelte";
import DemoBanner from "$demo-banner";
import { isTauri } from "./lib/api/tauri";
import { DEMO_MODE } from "./lib/demo/demo.constants";
import { prepareLanguage } from "./lib/i18n/i18n.svelte";
import { applySavedTheme } from "./platform/theme";
import { start } from "./lib/state/session";
import { setLockWarningCard, setToastCard } from "./lib/state/toasts";
import { followUpdates } from "./lib/updates/updates.svelte";
import { logError, logWarning } from "./lib/errors/log.utils";
import { guardDrags } from "./lib/drag.utils";

guardDrags(window);
setToastCard(ToastCard);
setLockWarningCard(LockWarningToast);
applySavedTheme();

if (isTauri()) {
  window.addEventListener("contextmenu", (event) => {
    const editable =
      event.target instanceof Element && event.target.closest("input, textarea, [contenteditable]");

    if (!editable && !window.getSelection()?.toString()) {
      event.preventDefault();
    }
  });
}

// ! Web dashboard only, where a browser allows a service worker (HTTPS or localhost), never the
// demo (no offline screen there, and `sw.js` must not shadow the host site's own). A relative
// path, not `/sw.js`: the dashboard may be served under a path prefix unknown at build time (a
// reverse proxy's sub-path, or Home Assistant's ingress path), and a relative `scriptURL` makes
// the browser resolve both the script and its default scope against that same directory.
if (
  !DEMO_MODE &&
  !isTauri() &&
  import.meta.env.PROD &&
  window.isSecureContext &&
  "serviceWorker" in navigator
) {
  navigator.serviceWorker
    .register("sw.js", { updateViaCache: "none" })
    .catch((e: unknown) => logWarning("the offline screen could not be set up", e));
}

const target = document.getElementById("app");

if (target) {
  prepareLanguage()
    .then(() => {
      // ! After `prepareLanguage()`, not before: the banner's text goes through `t.*()` too, and
      // the language chunk is not loaded yet at the top of this module.
      if (DEMO_MODE) {
        document.documentElement.classList.add("demo-mode");
        mount(DemoBanner, { target: document.body, anchor: target });
      }

      target.replaceChildren();
      mount(App, { target });

      return start();
    })
    .then(followUpdates)
    .catch((e: unknown) => logError("the interface could not start", e));
}
