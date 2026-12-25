import { accountName } from "../accounts/account-name";
import { NotificationStyle } from "../bindings/NotificationStyle";
import type { NotificationSampleType } from "../bindings/NotificationSampleType";
import type { SnapshotType } from "../bindings/SnapshotType";
import { t } from "../i18n/i18n.svelte";
import {
  DISCORD_CODE_BLOCK,
  DISCORD_MARKERS,
  MILESTONE_SEPARATORS,
  PERCENT_MAX,
  PREVIEW_ATTACHMENT_URL,
  PREVIEW_CASES,
  TELEGRAM_TAGS,
} from "./preview.constants";

// ! One run of a message's text as the client draws it: its styles, and its link if it is one.
export type PreviewSegmentType = {
  text: string;
  styles: NotificationStyle[];
  href: string | null;
  mention?: boolean;
};

const SAFE_LINK = /^https?:\/\//;
// ! A picture drawn in the page itself (an invented demo account's) shows as it is, like one on
// the web.
const SHOWN_PICTURE = /^(https?:\/\/|data:image\/)/;

const MENTION = /^<@(&?)\d+>/;

// ! Discord shows a mention by its name, which only the server knows.
const mentionLabel = (role: boolean): string =>
  `@${role ? t.notify_mention_role() : t.notify_mention_member()}`;

const mentionSegment = (text: string, styles: Set<NotificationStyle>): PreviewSegmentType => ({
  ...segment(text, styles, null),
  mention: true,
});

const STYLE_ORDER = Object.values(NotificationStyle);

const segment = (
  text: string,
  styles: Set<NotificationStyle>,
  href: string | null,
): PreviewSegmentType => ({
  text,
  styles: STYLE_ORDER.filter((style) => styles.has(style)),
  href: href !== null && SAFE_LINK.test(href) ? href : null,
});

const toggled = (styles: Set<NotificationStyle>, style: NotificationStyle): void => {
  if (!styles.delete(style)) {
    styles.add(style);
  }
};

const merged = (segments: PreviewSegmentType[]): PreviewSegmentType[] =>
  segments.reduce<PreviewSegmentType[]>((runs, next) => {
    const last = runs.at(-1);

    if (
      last &&
      !last.mention &&
      !next.mention &&
      last.href === next.href &&
      last.styles.join() === next.styles.join()
    ) {
      last.text += next.text;
    } else if (next.text) {
      runs.push({ ...next });
    }

    return runs;
  }, []);

// ! The Markdown the miner writes into an embed: `\` escapes, the line's styles, inline code
// shown as typed, and `[name](url)`.
const discordRuns = (
  markdown: string,
  styles: Set<NotificationStyle>,
  href: string | null,
): PreviewSegmentType[] => {
  const out: PreviewSegmentType[] = [];
  let index = 0;

  const closingBracket = (from: number): number => {
    for (let at = from; at < markdown.length; at += 1) {
      if (markdown[at] === "\\") {
        at += 1;
      } else if (markdown[at] === "]") {
        return at;
      }
    }

    return -1;
  };

  while (index < markdown.length) {
    const char = markdown[index];
    const marker = DISCORD_MARKERS.find(([text]) => markdown.startsWith(text, index));
    const blockEnd = markdown.startsWith(DISCORD_CODE_BLOCK, index)
      ? markdown.indexOf(DISCORD_CODE_BLOCK, index + DISCORD_CODE_BLOCK.length)
      : -1;
    const mention = char === "<" ? MENTION.exec(markdown.slice(index)) : null;
    const codeEnd = char === "`" ? markdown.indexOf("`", index + 1) : -1;

    if (char === "\\" && index + 1 < markdown.length) {
      out.push(segment(markdown[index + 1] ?? "", styles, href));
      index += 2;
    } else if (mention) {
      out.push(mentionSegment(mentionLabel(mention[1] === "&"), styles));
      index += mention[0].length;
    } else if (blockEnd > index) {
      const block = markdown.slice(index + DISCORD_CODE_BLOCK.length, blockEnd);

      out.push(
        segment(
          block.replace(/^\n/, "").replace(/\n$/, ""),
          new Set([NotificationStyle.CODE_BLOCK]),
          href,
        ),
      );
      index = blockEnd + DISCORD_CODE_BLOCK.length;
    } else if (codeEnd > index) {
      out.push(
        segment(
          markdown.slice(index + 1, codeEnd),
          new Set([...styles, NotificationStyle.CODE]),
          href,
        ),
      );
      index = codeEnd + 1;
    } else if (marker) {
      toggled(styles, marker[1]);
      index += marker[0].length;
    } else if (char === "[" && href === null) {
      const close = closingBracket(index + 1);
      const urlEnd = close >= 0 && markdown[close + 1] === "(" ? markdown.indexOf(")", close) : -1;

      if (urlEnd < 0) {
        out.push(segment(char, styles, null));
        index += 1;
        continue;
      }

      out.push(
        ...discordRuns(
          markdown.slice(index + 1, close),
          new Set(styles),
          markdown.slice(close + 2, urlEnd),
        ),
      );
      index = urlEnd + 1;
    } else {
      out.push(segment(char, styles, href));
      index += 1;
    }
  }

  return out;
};

export const discordSegments = (markdown: string): PreviewSegmentType[] =>
  merged(discordRuns(markdown, new Set(), null));

// ! The message's own text above its embed: only mentions, one after the other.
export const mentionSegments = (content: string): PreviewSegmentType[] =>
  content.split(" ").flatMap((text, index) => {
    const mention = MENTION.exec(text);
    const shown = mentionSegment(
      mention ? mentionLabel(mention[1] === "&") : text,
      new Set<NotificationStyle>(),
    );

    return index > 0 ? [segment(" ", new Set(), null), shown] : [shown];
  });

const ENTITIES: Record<string, string> = { "&amp;": "&", "&lt;": "<", "&gt;": ">", "&quot;": '"' };

const unescaped = (html: string): string =>
  html.replace(/&(?:amp|lt|gt|quot);/g, (entity) => ENTITIES[entity] ?? entity);

const TELEGRAM_TAG = /<(\/?)(b|i|u|s|code|pre|tg-spoiler)>|<a href="([^"]*)">|<\/a>/g;

// ! The HTML the miner sends Telegram: its style tags, `<a href>` and the four escaped characters.
export const telegramSegments = (html: string): PreviewSegmentType[] => {
  const out: PreviewSegmentType[] = [];
  const styles = new Set<NotificationStyle>();
  let href: string | null = null;
  let last = 0;

  for (const match of html.matchAll(TELEGRAM_TAG)) {
    out.push(segment(unescaped(html.slice(last, match.index)), styles, href));
    last = match.index + match[0].length;

    const [tag, closing, name, link] = match;
    const style = name ? TELEGRAM_TAGS[name] : undefined;

    if (style) {
      if (closing) {
        styles.delete(style);
      } else {
        styles.add(style);
      }
    } else if (tag === "</a>") {
      href = null;
    } else {
      href = unescaped(link);
    }
  }

  out.push(segment(unescaped(html.slice(last)), styles, href));

  return merged(out);
};

// ! A picture the miner sends with the message itself (its logo, in a test) has no address of its
// own: it reads as the app's own.
export const previewImage = (
  url: string | undefined,
  own: string = PREVIEW_ATTACHMENT_URL,
): string | null => {
  if (!url) {
    return null;
  }

  return SHOWN_PICTURE.test(url) ? url : own;
};

type AccountType = SnapshotType["accounts"][number];
type CampaignType = NonNullable<AccountType["other_campaigns"][number]>;

// ! What the account farms next when it watches no Drop now: its first queued campaign, its first
// Drop not claimed yet and that Drop's reward picture.
const nextDrop = (
  account: AccountType,
  campaignOf: (account: AccountType, id: string) => CampaignType | undefined,
) => {
  const queued = account.queue.at(0);
  const campaign = queued ? campaignOf(account, queued.campaign_id) : undefined;
  const drop = campaign?.drops.find((item) => !item.claimed) ?? campaign?.drops[0];

  return queued
    ? {
        campaign: campaign?.name ?? queued.name,
        category: queued.category,
        drop: drop?.name,
        reward: drop?.benefits.find((benefit) => benefit.image_url)?.image_url,
        minutes: drop?.current_minutes,
        required: drop?.required_minutes,
      }
    : undefined;
};

// ! What the page knows of the user's own mining, one sample per account and more, up to the `max`
// the miner reads: each takes its account in turn and one of that account's own channels (the Drop
// ones first, the next one on its next turn, else the channels of its list) with its own counts, so
// the rotation shows them all; without a Drop watched now, its next queued campaign. The miner tells
// the account's own latest event of a kind again where it has one (`account_id`). Every name and
// picture still missing stays the miner's test sample.
export const notificationSamples = (
  snapshot: SnapshotType | null,
  max: number,
  campaignOf: (account: AccountType, id: string) => CampaignType | undefined,
): NotificationSampleType[] => {
  const accounts = snapshot?.accounts ?? [];
  const count = Math.min(max, Math.max(accounts.length, PREVIEW_CASES.length));

  return Array.from({ length: count }, (_, index) => {
    const counts = PREVIEW_CASES[index % PREVIEW_CASES.length];
    const account = accounts.length > 0 ? accounts[index % accounts.length] : undefined;
    const turn = accounts.length > 0 ? Math.floor(index / accounts.length) : 0;
    const slots = [...(account?.slots ?? [])].sort(
      (left, right) => Number(Boolean(right.drop)) - Number(Boolean(left.drop)),
    );
    const slot = slots.length > 0 ? slots[turn % slots.length] : undefined;
    const listed = (account?.streamers ?? []).filter((streamer) => streamer.channel);
    const streamer = listed.length > 0 ? listed[turn % listed.length] : undefined;
    const channel = slot?.channel ?? streamer?.channel;
    const drop = slot?.drop;
    const next = drop || !account ? undefined : nextDrop(account, campaignOf);
    const category = next?.category ?? channel?.category;

    return {
      account_id: account?.id,
      account_name: account && accountName(account),
      account_avatar: account?.avatar_url,
      channel: channel?.login,
      channel_name: channel?.display_name,
      avatar: channel?.avatar_url,
      category: drop?.category ?? category?.name,
      category_slug: category?.slug,
      art: category?.box_art_url,
      campaign: drop?.campaign_name ?? next?.campaign,
      drop: drop?.drop_name ?? next?.drop,
      reward: drop?.image_url ?? next?.reward,
      minutes: drop?.current_minutes ?? next?.minutes ?? counts.minutes,
      required: drop?.required_minutes ?? next?.required ?? counts.required,
      points: counts.points,
      balance: slot?.points?.balance ?? streamer?.points.balance ?? counts.balance,
    };
  });
};

// ! « 50, 90, 100 » as the miner keeps it: whole percents, each once, in order; `null` when a
// part is not one, or there are too many.
export const parseMilestones = (text: string, max: number): number[] | null => {
  const parts = text.split(MILESTONE_SEPARATORS).filter(Boolean);
  const values = parts.map(Number);

  if (
    values.length === 0 ||
    values.some((value) => !Number.isInteger(value) || value < 1 || value > PERCENT_MAX)
  ) {
    return null;
  }

  const unique = [...new Set(values)].sort((left, right) => left - right);

  return unique.length <= max ? unique : null;
};
