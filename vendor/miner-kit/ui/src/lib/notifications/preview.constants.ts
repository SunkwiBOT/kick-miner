import { NotificationStyle } from "../bindings/NotificationStyle";
import { publicAsset } from "../public-asset.utils";

export const PREVIEW_ATTACHMENT_URL = publicAsset("/app-icon.png");

// ! The page asks the miner again once the typing pauses.
export const PREVIEW_DEBOUNCE_MS = 250;

// ! The preview moves on to its next sample this often, its seconds counted down beside it.
export const PREVIEW_ROTATION_MS = 2000;

// ! What each sample of the preview counts, so the rotation shows different values.
export const PREVIEW_CASES: {
  minutes: number;
  required: number;
  points: number;
  balance: number;
}[] = [
  { minutes: 45, required: 60, points: 50, balance: 12_340 },
  { minutes: 72, required: 240, points: 250, balance: 48_210 },
  { minutes: 15, required: 120, points: 1_000, balance: 3_875 },
  { minutes: 162, required: 180, points: 10, balance: 96_400 },
];

export const PERCENT_MAX = 100;

export const MILESTONE_SEPARATORS = /[\s,;]+/;

export const MILESTONES_EXAMPLE = "50, 90, 100";

// ! How the miner fences a code block on Discord (`miner-kit` `DiscordLine`): its first and last
// line breaks are the fences'.
export const DISCORD_CODE_BLOCK = "```";

// ! The markers the miner writes into Discord's Markdown, longest first so `**` is never read as two `*`.
export const DISCORD_MARKERS: [string, NotificationStyle][] = [
  ["**", NotificationStyle.BOLD],
  ["__", NotificationStyle.UNDERLINE],
  ["~~", NotificationStyle.STRIKE],
  ["||", NotificationStyle.SPOILER],
  ["*", NotificationStyle.ITALIC],
];

// ! The tags the miner writes into Telegram's HTML.
export const TELEGRAM_TAGS: Record<string, NotificationStyle> = {
  b: NotificationStyle.BOLD,
  i: NotificationStyle.ITALIC,
  u: NotificationStyle.UNDERLINE,
  s: NotificationStyle.STRIKE,
  code: NotificationStyle.CODE,
  pre: NotificationStyle.CODE_BLOCK,
  "tg-spoiler": NotificationStyle.SPOILER,
};
