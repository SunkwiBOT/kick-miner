import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import { AccountStatus } from "../bindings/AccountStatus";
import type { CampaignType } from "../bindings/CampaignType";
import { ErrorApiMessage } from "../bindings/ErrorApiMessage";
import { SlotPurposeKind } from "../bindings/SlotPurposeKind";
import { SlotsMode } from "../bindings/SlotsMode";
import { campaignOf } from "../catalogue/catalogue.svelte";
import { ownsChannel } from "./own-channel";
import { number } from "../format.utils";
import { t } from "../i18n/i18n.svelte";
import type { SupportOfferType } from "../points/points.utils";
import { coreLimits } from "../state/limits";
import { AccountSettingsSection } from "../state/routes.constants";
import { openSettingsSection } from "../state/section-spy.svelte";
import { Page } from "../state/state.constants";
import { linkMarker, strong, type TextLinkType } from "../text.utils";
import type { FarmMasterKey } from "./farm.utils";
import { streamerView } from "./streamer-view.utils";
import {
  POINTS_SWITCH,
  type FarmSwitchType,
  campaignSwitches,
  farmsCampaigns,
  farmsPoints,
  masterLinks,
  openCampaignMasters,
  openPointsMaster,
} from "./farm-switches";

// ! One campaign side farmed, the switch of the other off: what is said, that switch's name
// (`linkMarker(0)`) a link to it.
export type FarmHalfType = { text: string; setting: string; off: FarmMasterKey };

// ! A setting that is off: its name, the way to it, and what turns it on.
export type SettingOffType = { setting: string; open: () => void; turnOn: () => void };

// ! What the platform decides about an account's places (`PLATFORM_PLACES`): whether a Drop is
// farmed beside the credited points channels (`SlotsMode.TWO_POINTS_CHANNELS`, where the platform
// has that mode), and that mode's own title; whether a campaign takes one of the credited places
// itself; whether it gives a badge; and what its farm switches say when they leave no campaign,
// only one kind of them, or nothing at all to farm.
export type PlacesPlatformType = {
  // ! The platform's own switch that watches a channel with nothing to farm, while this account has it
  // off: its name, and the way to it. Left out where the platform has none.
  idleOff?: (account: AccountSnapshotType) => SettingOffType | null;
  // ! The Drop's channel watched beside the credited points channels while this mode is chosen;
  // `null` where the platform credits a Drop only on a channel watched alone, none for points
  // (its `SlotsMode` then has no such mode at all).
  beside: { on: (account: AccountSnapshotType) => boolean; setting: () => string } | null;
  shared: (campaign: CampaignType) => boolean;
  badge: (campaign: CampaignType) => boolean;
  // ! It and `farmNothing` name the master switches in the order of `masterLinks`.
  farmOff: () => string;
  farmHalf: (account: AccountSnapshotType) => FarmHalfType | null;
  farmNothing: () => string;
  // ! The codes only this platform's core gives a read it got no answer to.
  unanswered: readonly ErrorApiMessage[];
  // ! The app's own support channel, kept out of the account's list count, when it has one and
  // the account is not that channel's own.
  supportLogin: (account: AccountSnapshotType) => string | null;
};

// ! What the place of the Drop or badge does right now.
export enum DropPlace {
  // ! A Drop farmed beside the credited points channels.
  BESIDE = "BESIDE",
  // ! A Drop or badge taking one of the credited places.
  SHARED = "SHARED",
  // ! Campaigns farmed, none with a live channel right now.
  WAITING = "WAITING",
  // ! Every campaign switch off.
  OFF = "OFF",
}

// ! Why nothing is known yet of what the platform has for an account: no word then of what is live
// or to be farmed.
export enum PlacesUnread {
  // ! Its first read is not over.
  READING = "READING",
  // ! The last one got no answer.
  UNANSWERED = "UNANSWERED",
}

const UNANSWERED: readonly ErrorApiMessage[] = [
  ErrorApiMessage.NETWORK_ERROR,
  ErrorApiMessage.DATA_BLOCKED,
  ErrorApiMessage.INVALID_RESPONSE,
];

const placesUnread = (
  { problem, status }: AccountSnapshotType,
  platform: PlacesPlatformType,
): PlacesUnread | null => {
  if (problem && (UNANSWERED.includes(problem) || platform.unanswered.includes(problem))) {
    return PlacesUnread.UNANSWERED;
  }

  return status === AccountStatus.STARTING ? PlacesUnread.READING : null;
};

export type PlaceFactsType = {
  unread: PlacesUnread | null;
  // ! The master switches: some campaign side on, channel points on.
  campaigns: boolean;
  points: boolean;
  // ! The credited places the account's « slots » setting allows.
  places: number;
  credited: number;
  beside: boolean;
  // ! A Drop's channel is watched alone (`PlacesPlatformType.beside` is `null`).
  alone: boolean;
  drop: DropPlace;
  badge: boolean;
  pointsWatched: number;
  listed: number;
  paused: boolean;
};

export const placeFacts = (
  account: AccountSnapshotType,
  platform: PlacesPlatformType,
): PlaceFactsType => {
  const supportLogin = platform.supportLogin(account);
  const credited = coreLimits().max_watched_channels;
  const dropSlot = account.slots.find((slot) => slot.purpose.kind === SlotPurposeKind.DROP);
  const campaign = dropSlot?.drop ? campaignOf(account, dropSlot.drop.campaign_id) : undefined;
  const places = account.settings.slots_mode === SlotsMode.SINGLE_CHANNEL ? 1 : credited;
  const beside = platform.beside?.on(account) ?? false;
  const shared = campaign ? platform.shared(campaign) : false;
  const campaigns = farmsCampaigns(account.settings);
  const pointsOn = farmsPoints(account.settings);
  const drop = !campaigns
    ? DropPlace.OFF
    : !dropSlot
      ? DropPlace.WAITING
      : beside && !shared && places >= credited && pointsOn
        ? DropPlace.BESIDE
        : DropPlace.SHARED;
  const points = account.slots.filter((slot) => slot.purpose.kind === SlotPurposeKind.POINTS);
  const channelPoints = account.settings.channel_points;

  return {
    unread: placesUnread(account, platform),
    campaigns,
    points: pointsOn,
    places,
    credited,
    beside,
    alone: platform.beside === null,
    drop,
    badge: campaign ? platform.badge(campaign) : false,
    // ! The Drop's channel among the best points channels counts as one of them.
    pointsWatched:
      points.length + (drop === DropPlace.BESIDE && account.capacity === credited ? 1 : 0),
    listed: channelPoints.streamers.filter(
      (streamer) =>
        streamer.enabled &&
        streamer.login !== supportLogin &&
        !ownsChannel(account, streamerView(account, streamer.login)?.channel?.id),
    ).length,
    paused: account.status === AccountStatus.PAUSED,
  };
};

export type CountedType = { count: number; formattedCount: string };

const counted = (count: number): CountedType => ({
  count,
  formattedCount: strong(count),
});

const named = (name: string): string => strong(name);

// ! How many places go to channel points for these switches and what the Drop's place does now.
export const pointsPlaces = (facts: PlaceFactsType): number => {
  if (!facts.points) {
    return 0;
  }

  if (facts.drop === DropPlace.OFF || facts.drop === DropPlace.WAITING) {
    return facts.places;
  }

  if (facts.alone) {
    return 0;
  }

  return facts.drop === DropPlace.BESIDE ? facts.credited : facts.places - 1;
};

// ! One sentence: how this account uses its places right now.
export const placesSentence = (facts: PlaceFactsType, platform: PlacesPlatformType): string => {
  if (!facts.campaigns && !facts.points) {
    return platform.farmNothing();
  }

  if (!facts.points) {
    return t.overview_places_points_off({ setting: named(POINTS_SWITCH.label()) });
  }

  if (facts.drop === DropPlace.OFF) {
    return `${platform.farmOff()} ${t.overview_places_farm_off(counted(facts.places))}`;
  }

  if (facts.places === 1) {
    if (facts.drop === DropPlace.WAITING) {
      return t.overview_places_one_waiting();
    }

    return facts.badge ? t.overview_places_one_badge() : t.overview_places_one_drop();
  }

  if (facts.drop === DropPlace.BESIDE) {
    return t.overview_places_beside({
      ...counted(facts.credited),
      campaign: facts.badge ? "badge" : "drop",
    });
  }

  if (facts.drop === DropPlace.SHARED) {
    if (!platform.beside) {
      return t.overview_places_shared_drop(counted(1));
    }

    if (!facts.beside) {
      return t.overview_places_shared_no_beside({
        ...counted(facts.credited),
        mode: linkMarker(0),
      });
    }

    return facts.badge
      ? t.overview_places_shared_badge(counted(facts.credited))
      : t.overview_places_shared_drop(counted(facts.credited));
  }

  return t.overview_places_waiting(counted(facts.places));
};

// ! Why free points places stay free: the list is empty, or none of it is live.
export enum FreeReason {
  EMPTY_LIST = "EMPTY_LIST",
  OFFLINE = "OFFLINE",
}

const FREE_SENTENCES: Record<FreeReason, (count: CountedType) => string> = {
  [FreeReason.EMPTY_LIST]: (count) => t.overview_free_empty(count),
  [FreeReason.OFFLINE]: (count) => t.overview_free_offline(count),
};

export const freeReason = (facts: PlaceFactsType): FreeReason =>
  facts.listed === 0 ? FreeReason.EMPTY_LIST : FreeReason.OFFLINE;

// ! A free points place says why no channel takes it, never « nothing to watch »: the Drop's
// channel may be watched meanwhile (`idleSentence` is for nothing watched at all).
const FREE_IDLE: Record<FreeReason, () => string> = {
  [FreeReason.EMPTY_LIST]: () => t.overview_points_none_empty(),
  [FreeReason.OFFLINE]: () => t.overview_points_none_offline(),
};

// ! In place of what no channel or campaign gives, while nothing could be read of them.
const UNREAD: Record<PlacesUnread, () => string> = {
  [PlacesUnread.READING]: () => t.overview_reading(),
  [PlacesUnread.UNANSWERED]: () => t.overview_unread(),
};

export const unreadSentence = (unread: PlacesUnread | null): string | null =>
  unread && UNREAD[unread]();

export const freeIdleSentence = (facts: PlaceFactsType): string =>
  unreadSentence(facts.unread) ?? FREE_IDLE[freeReason(facts)]();

// ! `null` while the Drop's channel is watched before its progress is read: nothing to say.
export const dropIdleReason = (facts: PlaceFactsType): string | null => {
  switch (facts.drop) {
    case DropPlace.OFF:
      return t.overview_off_drops_title();
    case DropPlace.WAITING:
      return unreadSentence(facts.unread) ?? t.overview_now_no_campaign();
    default:
      return null;
  }
};

export const pointsIdleReason = (facts: PlaceFactsType): string => {
  if (!facts.points) {
    return t.overview_off_points_title();
  }

  const places = pointsPlaces(facts);

  if (places === 0) {
    return facts.places === 1
      ? t.overview_off_one_title()
      : t.overview_now_taken(counted(facts.credited));
  }

  if (facts.pointsWatched >= places) {
    return t.overview_now_drop_earns(counted(facts.credited));
  }

  return freeIdleSentence(facts);
};

// ! With a support offer, the platform's own sentence carries both the reason and the offer, so
// each language joins them its own way.
export const freeSentence = (
  facts: PlaceFactsType,
  free: number,
  offer: SupportOfferType | null,
): string => {
  const reason = freeReason(facts);

  return offer ? offer.free(reason, counted(free)) : FREE_SENTENCES[reason](counted(free));
};

// ! `links`: what its text names (`linkMarker`), from the account's id.
export type PlacesNoticeType = {
  title: string;
  text: string;
  links: (accountId: string) => TextLinkType[];
  free: number;
};

// ! The free places' tip: only while a points place is known to be free.
export const placesNotice = (
  facts: PlaceFactsType,
  platform: PlacesPlatformType,
  offer: SupportOfferType | null,
): PlacesNoticeType | null => {
  const free =
    facts.paused || facts.unread ? 0 : Math.max(0, pointsPlaces(facts) - facts.pointsWatched);

  if (free === 0) {
    return null;
  }

  return {
    // ! A title is plain text: its count shows as written, never through the sentence's bold marks.
    title: t.overview_free_title({ count: free, formattedCount: number(free) }),
    text: `${placesSentence(facts, platform)} ${freeSentence(facts, free, offer)}`,
    links: (accountId) =>
      facts.drop === DropPlace.OFF || !platform.beside
        ? masterLinks(accountId)
        : [{ label: platform.beside.setting(), open: () => openSlots(accountId) }],
    free,
  };
};

// ! The overview's modules: always the credited places plus the Drop's (the Drop or badge, then
// the points places), a place the settings close shown with why and the setting that opens it.
// With one place, the first one takes the Drop or badge, else a points channel.
export enum PlaceKind {
  DROP = "DROP",
  POINTS = "POINTS",
  EITHER = "EITHER",
}

// ! `open`: the way to the switch or setting that opens the place, from the account's id.
// `links`: what its text names (`linkMarker`). `switches`: what keeps the place off, none where it is a
// choice rather than a switch.
export type PlaceOffType = {
  title: string;
  text: string;
  links: (accountId: string) => TextLinkType[];
  switches: readonly FarmSwitchType[];
  open: (accountId: string) => void;
};

export type PlaceType = { kind: PlaceKind; off: PlaceOffType | null };

const on = (kind: PlaceKind): PlaceType => ({ kind, off: null });

const openSlots = (accountId: string): void =>
  openSettingsSection(Page.ACCOUNT_SETTINGS, AccountSettingsSection.SLOTS, accountId);

const oneChannel = (): PlaceType => ({
  kind: PlaceKind.POINTS,
  off: {
    title: t.overview_off_one_title(),
    text: t.overview_off_one_text({ mode: linkMarker(0) }),
    links: (accountId) => [
      { label: t.slots_mode_single_title(), open: () => openSlots(accountId) },
    ],
    switches: [],
    open: openSlots,
  },
});

const repeat = (place: PlaceType, count: number): PlaceType[] =>
  Array.from({ length: count }, () => place);

export const placeLayout = (facts: PlaceFactsType, platform: PlacesPlatformType): PlaceType[] => {
  const pointsRest = repeat(on(PlaceKind.POINTS), facts.credited - 1);
  const campaignsOff: PlaceType = {
    kind: PlaceKind.DROP,
    off: {
      title: t.overview_off_drops_title(),
      text: platform.farmOff(),
      links: masterLinks,
      switches: campaignSwitches(),
      open: openCampaignMasters,
    },
  };

  if (!facts.points) {
    const off: PlaceType = {
      kind: PlaceKind.POINTS,
      off: {
        title: t.overview_off_points_title(),
        text: t.overview_off_points_text({ setting: linkMarker(0) }),
        links: (accountId) => [
          { label: POINTS_SWITCH.label(), open: () => openPointsMaster(accountId) },
        ],
        switches: [POINTS_SWITCH],
        open: openPointsMaster,
      },
    };

    return [facts.campaigns ? on(PlaceKind.DROP) : campaignsOff, ...repeat(off, facts.credited)];
  }

  if (!facts.campaigns) {
    return facts.places === 1
      ? [campaignsOff, on(PlaceKind.POINTS), ...repeat(oneChannel(), facts.credited - 1)]
      : [campaignsOff, on(PlaceKind.POINTS), ...pointsRest];
  }

  if (facts.places === 1) {
    return [on(PlaceKind.EITHER), ...repeat(oneChannel(), facts.credited)];
  }

  if (facts.beside) {
    return [on(PlaceKind.DROP), ...repeat(on(PlaceKind.POINTS), facts.credited)];
  }

  if (!platform.beside) {
    return [on(PlaceKind.EITHER), ...pointsRest];
  }

  const { setting } = platform.beside;

  return [
    on(PlaceKind.EITHER),
    ...pointsRest,
    {
      kind: PlaceKind.POINTS,
      off: {
        title: t.overview_off_beside_title(),
        text: t.overview_off_beside_text({ mode: linkMarker(0) }),
        links: (accountId) => [{ label: setting(), open: () => openSlots(accountId) }],
        switches: [],
        open: openSlots,
      },
    },
  ];
};

// ! Nothing watched at all, while something is farmed: what the account waits for.
// ! In place of a list of the account's own that is empty: whether it could be read at all.
export const accountUnread = (
  account: AccountSnapshotType,
  platform: PlacesPlatformType,
): string | null => unreadSentence(placesUnread(account, platform));

export const idleSentence = (facts: PlaceFactsType): string => {
  if (facts.unread) {
    return facts.unread === PlacesUnread.READING ? t.overview_reading() : t.overview_idle_unread();
  }

  if (!facts.points) {
    return t.overview_idle_drops();
  }

  if (facts.drop === DropPlace.OFF) {
    return facts.listed === 0 ? t.overview_idle_list_empty() : t.overview_idle_list_offline();
  }

  return t.overview_idle_all();
};
