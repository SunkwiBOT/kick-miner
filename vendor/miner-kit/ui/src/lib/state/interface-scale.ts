import { getCurrentWebview } from "@tauri-apps/api/webview";

import { isTauri } from "../api/tauri";
import type { CoreLimitsType } from "../bindings/CoreLimitsType";
import { logWarning } from "../errors/log.utils";

export enum ScaleShortcut {
  BIGGER = "BIGGER",
  SMALLER = "SMALLER",
  RESET = "RESET",
}

// ! The key each shortcut is shown with, beside Ctrl (⌘ on a Mac).
export const SCALE_SHORTCUT_KEYS: Record<ScaleShortcut, string> = {
  [ScaleShortcut.BIGGER]: "+",
  [ScaleShortcut.SMALLER]: "-",
  [ScaleShortcut.RESET]: "0",
};

// ! The key's own character first, whatever the layout; then the keypad, and the 0 key, which a
// layout may move behind Shift (AZERTY).
const SHORTCUT_KEYS: Partial<Record<string, ScaleShortcut>> = {
  "+": ScaleShortcut.BIGGER,
  "=": ScaleShortcut.BIGGER,
  "-": ScaleShortcut.SMALLER,
  "0": ScaleShortcut.RESET,
};

const SHORTCUT_CODES: Partial<Record<string, ScaleShortcut>> = {
  NumpadAdd: ScaleShortcut.BIGGER,
  NumpadSubtract: ScaleShortcut.SMALLER,
  Numpad0: ScaleShortcut.RESET,
  Digit0: ScaleShortcut.RESET,
};

export const scaleShortcut = (event: KeyboardEvent): ScaleShortcut | null =>
  (event.ctrlKey || event.metaKey) && !event.altKey
    ? (SHORTCUT_KEYS[event.key] ?? SHORTCUT_CODES[event.code] ?? null)
    : null;

// ! One step at a time, staying on the last one at either end.
export const scaleAfter = (
  shortcut: ScaleShortcut,
  current: number,
  limits: Pick<CoreLimitsType, "interface_scales" | "interface_scale_default">,
): number => {
  switch (shortcut) {
    case ScaleShortcut.BIGGER:
      return limits.interface_scales.find((scale) => scale > current) ?? current;
    case ScaleShortcut.SMALLER:
      return limits.interface_scales.findLast((scale) => scale < current) ?? current;
    case ScaleShortcut.RESET:
      return limits.interface_scale_default;
  }
};

// ! The desktop app set the saved size before its window showed: only a change is sent.
let applied: number | null = null;

export const applyInterfaceScale = (percent: number): void => {
  if (!isTauri() || percent === applied) {
    return;
  }

  applied = percent;
  getCurrentWebview()
    .setZoom(percent / 100)
    .catch((e: unknown) => logWarning("interface size not applied", e));
};
