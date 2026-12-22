import { IconName } from "../../lib/icons.constants";
import {
  CONTROL_KEY,
  COMMAND_KEY,
  SPACE_KEY,
  namedKey,
  type ShortcutKeyType,
} from "../ui/keys.constants";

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

const WINDOWS_KEY: ShortcutKeyType = { name: "Windows", icon: IconName.WINDOWS_KEY };

// ! Each system's own emoji panel, as its makers document it: Microsoft (« Windows logo key +
// period »), Apple (« Control-Command-Space », « Fn/Globe-E »), Fedora's emoji input page for
// GNOME (IBus, Super + period; Ctrl + period in GTK apps) and KDE Plasma (Meta + period, copied).
export const EMOJI_SHORTCUTS: {
  system: string;
  keys: ShortcutKeyType[][];
  note?: EmojiShortcutNote;
}[] = [
  { system: "Windows", keys: [[WINDOWS_KEY, namedKey(".")]] },
  {
    system: "macOS",
    keys: [
      [CONTROL_KEY, COMMAND_KEY, namedKey(SPACE_KEY)],
      [namedKey("Fn"), namedKey("E")],
    ],
  },
  {
    system: "Linux · GNOME",
    keys: [[{ ...WINDOWS_KEY, name: "Super" }, namedKey(".")]],
    note: EmojiShortcutNote.GNOME,
  },
  {
    system: "Linux · KDE Plasma",
    keys: [[{ ...WINDOWS_KEY, name: "Meta" }, namedKey(".")]],
    note: EmojiShortcutNote.KDE,
  },
];
