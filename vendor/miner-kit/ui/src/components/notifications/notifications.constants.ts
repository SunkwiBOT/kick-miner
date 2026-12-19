import { IconName } from "../../lib/icons.constants";

// ! Discord's own tag beside a webhook's name, the same word in every client language.
export const DISCORD_APP_TAG = "APP";

// ! Discord lays inline fields out three to a row: a row of one, two or three shares these columns.
export const DISCORD_FIELDS_PER_ROW = 3;

export const DISCORD_FIELD_COLUMNS = 12;

export const DISCORD_LINK_CLASSES = "text-[#00a8fc] hover:underline";

export const TELEGRAM_LINK_CLASSES = "text-[#6ab3f3] hover:underline";

export const DISCORD_DEFAULT_COLOR = "#1e1f22";

export enum EmojiShortcutNote {
  GNOME = "GNOME",
  KDE = "KDE",
}

// ! Key names are the same words on every keyboard, the space bar aside.
export const SPACE_KEY = "Space";

// ! A key drawn as the glyph printed on it, its name still read out: the Windows logo for the
// key Windows, GNOME (Super) and KDE (Meta) share, Apple's ⌃ and ⌘.
export type ShortcutKeyType = { name: string; icon: IconName | null };

const named = (name: string): ShortcutKeyType => ({ name, icon: null });

const WINDOWS_KEY: ShortcutKeyType = { name: "Windows", icon: IconName.WINDOWS_KEY };

// ! Each system's own emoji panel, as its makers document it: Microsoft (« Windows logo key +
// period »), Apple (« Control-Command-Space », « Fn/Globe-E »), Fedora's emoji input page for
// GNOME (IBus, Super + period; Ctrl + period in GTK apps) and KDE Plasma (Meta + period, copied).
export const EMOJI_SHORTCUTS: {
  system: string;
  keys: ShortcutKeyType[][];
  note?: EmojiShortcutNote;
}[] = [
  { system: "Windows", keys: [[WINDOWS_KEY, named(".")]] },
  {
    system: "macOS",
    keys: [
      [
        { name: "Control", icon: IconName.CONTROL_KEY },
        { name: "Command", icon: IconName.COMMAND_KEY },
        named(SPACE_KEY),
      ],
      [named("Fn"), named("E")],
    ],
  },
  {
    system: "Linux · GNOME",
    keys: [[{ ...WINDOWS_KEY, name: "Super" }, named(".")]],
    note: EmojiShortcutNote.GNOME,
  },
  {
    system: "Linux · KDE Plasma",
    keys: [[{ ...WINDOWS_KEY, name: "Meta" }, named(".")]],
    note: EmojiShortcutNote.KDE,
  },
];

export const EMOJI_KEY_CLASSES =
  "inline-flex items-center rounded-md border border-b-2 bg-muted px-1.5 py-0.5 font-mono text-xs font-medium";
