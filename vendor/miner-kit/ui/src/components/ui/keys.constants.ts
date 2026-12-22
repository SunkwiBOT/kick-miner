import { IconName } from "../../lib/icons.constants";

// ! Key names are the same words on every keyboard, the space bar aside.
export const SPACE_KEY = "Space";

// ! A key drawn as the glyph printed on it, its name still read out: the Windows logo for the
// key Windows, GNOME (Super) and KDE (Meta) share, Apple's ⌃ and ⌘.
export type ShortcutKeyType = { name: string; icon: IconName | null };

export const namedKey = (name: string): ShortcutKeyType => ({ name, icon: null });

export const COMMAND_KEY: ShortcutKeyType = { name: "Command", icon: IconName.COMMAND_KEY };

export const CONTROL_KEY: ShortcutKeyType = { name: "Control", icon: IconName.CONTROL_KEY };

export const KEY_CAP_CLASSES =
  "inline-flex items-center rounded-md border border-b-2 bg-muted px-1.5 py-0.5 font-mono text-xs font-medium";
