import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import type { CampaignType } from "../bindings/CampaignType";
import { LeftOutReason } from "../bindings/LeftOutReason";
import { QueueBlock } from "../bindings/QueueBlock";
import type { QueueItemType } from "../bindings/QueueItemType";
import { QueueReason } from "../bindings/QueueReason";
import { ignoredRewardIds } from "./exclusions.utils";
import { PLATFORM_FARM_MASTERS } from "../../platform/farm";
import type { ExcludedByType } from "../bindings/ExcludedByType";
import type { FarmRowKind } from "../bindings/FarmRowKind";
import type { FarmMasterViewType } from "./farm.utils";
import { minesCampaign } from "../catalogue/campaign-progress.utils";
import { campaignMatches } from "../catalogue/campaign.utils";
import { campaignLinkRanked, campaignNeedsLink } from "../../platform/campaigns";
import {
  PLATFORM_FACET_VALUES,
  platformFacets,
  unwatchedState,
  type PlatformFacetValueType,
} from "../../platform/campaign-views";
import { PLATFORM_QUEUE_BLOCK_STATES } from "../../platform/campaign-states";
import { dropDone, dropNeedsSub, dropOwned, dropWatched } from "../../platform/drops";
import { normalizeSearch } from "../search/search.utils";
import { MINUTE_MS } from "../time/time.constants";
import {
  CAMPAIGN_FACETS,
  CAMPAIGN_STATES,
  CampaignFacet,
  CampaignGroup,
  CampaignState,
  FACET_SEPARATOR,
  LEFT_OUT_STATES,
  LinkFacet,
  PLANNING_STATUSES,
  STATE_GROUPS,
} from "./campaign-groups.constants";

export type AccountCampaignType = {
  campaign: CampaignType;
  state: CampaignState;
  queued: QueueItemType | null;
  // ! The account's excluded drops: they never count toward the campaign's facets.
  excluded: ReadonlySet<string>;
  // ! What keeps a left-out campaign out: the list and side that set it aside, the row of « What to
  // farm, in order », the master switches off.
  excludedBy?: ExcludedByType;
  row?: FarmRowKind;
  mastersOff?: FarmMasterViewType[];
};

export type CampaignGroupsType = Record<CampaignGroup, AccountCampaignType[]>;

// ! A server ahead of this build's bindings can carry an enum member this map does not know
// yet: looked up as a plain string, so a miss falls back instead of leaving a campaign stateless.
const lookupOrFallback = <V>(map: Record<string, V>, key: string, fallback: V): V =>
  (map as Record<string, V | undefined>)[key] ?? fallback;

export const QUEUE_BLOCK_STATES: Record<QueueBlock, CampaignState> = {
  [QueueBlock.NO_LIVE_CHANNEL]: CampaignState.NO_LIVE_CHANNEL,
  [QueueBlock.ONE_CAMPAIGN_AT_A_TIME]: CampaignState.QUEUED,
  [QueueBlock.SET_ASIDE]: CampaignState.SET_ASIDE,
  // ! `SlotsMode.SINGLE_CHANNEL` with channel points first: the single slot farms points this
  // time, same visual treatment as a campaign waiting its turn.
  [QueueBlock.SINGLE_POINTS_PRIORITY]: CampaignState.QUEUED,
  ...PLATFORM_QUEUE_BLOCK_STATES,
};

const queueState = (account: AccountSnapshotType, item: QueueItemType): CampaignState => {
  if (minesCampaign(account, item.campaign_id)) {
    return CampaignState.MINING;
  }

  return item.blocked
    ? lookupOrFallback(QUEUE_BLOCK_STATES, item.blocked, CampaignState.QUEUED)
    : CampaignState.QUEUED;
};

// ! Excluded drops are left out: the user opted out of them, they never count toward a campaign's claim state.
export const excludedDropIds = (account: AccountSnapshotType): ReadonlySet<string> =>
  new Set(ignoredRewardIds(account.settings.exclusions));

// ! A reward watched to the end waits for its claim until the platform counts it as claimed.
export const claimedState = (
  account: AccountSnapshotType,
  campaign: CampaignType,
): CampaignState => {
  const excluded = excludedDropIds(account);
  const drops = campaign.drops.filter((drop) => !excluded.has(drop.id));
  const refused = new Set(account.refused_claims);
  const unclaimed = drops.some(
    (drop) =>
      !dropDone(drop) &&
      !dropOwned(drop) &&
      !dropNeedsSub(drop) &&
      (drop.instance_id !== undefined || dropWatched(drop)),
  );
  const linking = campaignNeedsLink(campaign);

  if (drops.some((drop) => refused.has(drop.id))) {
    return CampaignState.CLAIM_FAILED;
  }

  if (unclaimed) {
    return linking && campaign.linked === false
      ? CampaignState.DONE_NOT_LINKED
      : CampaignState.DONE;
  }

  const unwatched = unwatchedState(drops);

  if (unwatched) {
    return unwatched;
  }

  return linking && campaign.linked === true ? CampaignState.CLAIMED_LINKED : CampaignState.CLAIMED;
};

// ! The queue and `left_out` come from one plan: a campaign in neither appeared since, and waits
// for the next one. Every one of the account's queued or left-out campaigns, each with its own
// state: grouped for the account's own page (a finished one has no group, see `accountCampaigns`),
// or scanned whole by the global timeline's own `claimedCampaigns`.
const accountCampaignEntries = (
  account: AccountSnapshotType,
  campaigns: readonly CampaignType[],
): AccountCampaignType[] => {
  const entries: AccountCampaignType[] = [];
  const byId = new Map(campaigns.map((campaign) => [campaign.id, campaign]));
  const reasons = new Map(account.left_out.map((item) => [item.campaign_id, item]));
  const mastersOff = PLATFORM_FARM_MASTERS.filter(
    (master) => !account.settings.farm.masters[master.key],
  );
  const excluded = excludedDropIds(account);

  for (const item of account.queue) {
    const campaign = byId.get(item.campaign_id);

    if (campaign) {
      entries.push({
        campaign,
        state: queueState(account, item),
        queued: item,
        excluded,
      });
    }
  }

  const queued = new Set(account.queue.map((item) => item.campaign_id));

  for (const campaign of campaigns) {
    const left = reasons.get(campaign.id);

    if (left === undefined || queued.has(campaign.id)) {
      continue;
    }

    const reason = left.reason;

    // ! Same reasoning as `queueState`: an unmapped reason falls back to `NOT_PINNED`,
    // kept in `STATE_GROUPS` below, instead of leaving `state` undefined.
    const state =
      reason === LeftOutReason.FINISHED
        ? claimedState(account, campaign)
        : lookupOrFallback(LEFT_OUT_STATES, reason, CampaignState.NOT_PINNED);

    entries.push({
      campaign,
      state,
      queued: null,
      excluded,
      excludedBy: left.excluded_by,
      row: left.row,
      mastersOff: mastersOff.filter((master) => master.takes?.(campaign) ?? true),
    });
  }

  return entries;
};

export const accountCampaigns = (
  account: AccountSnapshotType,
  campaigns: readonly CampaignType[],
): CampaignGroupsType => {
  const groups: CampaignGroupsType = {
    [CampaignGroup.TO_MINE]: [],
    [CampaignGroup.BLOCKED]: [],
  };

  for (const entry of accountCampaignEntries(account, campaigns)) {
    const group = STATE_GROUPS[entry.state];

    if (group !== undefined) {
      groups[group].push(entry);
    }
  }

  return groups;
};

// ! Every campaign kept out of the queue but the finished ones, which have nothing left to farm; a
// badge the account already owned was never farmed here, so it is one of them.
export const leftOutCampaigns = (
  account: AccountSnapshotType,
  campaigns: readonly CampaignType[],
): Map<string, AccountCampaignType> => {
  const finished = new Set(
    account.left_out.flatMap((item) =>
      item.reason === LeftOutReason.FINISHED ? [item.campaign_id] : [],
    ),
  );

  return new Map(
    accountCampaignEntries(account, campaigns).flatMap((entry) =>
      entry.queued || finished.has(entry.campaign.id) ? [] : [[entry.campaign.id, entry]],
    ),
  );
};

// ! Finished campaigns have no group of their own (`accountCampaigns` leaves them out): the
// global timeline's own Claimed filter scans every entry for the ones left with no group instead.
export const finishedCampaigns = (
  account: AccountSnapshotType,
  campaigns: readonly CampaignType[],
): AccountCampaignType[] =>
  accountCampaignEntries(account, campaigns).filter(
    (entry) => STATE_GROUPS[entry.state] === undefined,
  );

export const expectedStartIn = (
  account: AccountSnapshotType,
  item: QueueItemType,
  now: number,
): number | null =>
  item.expected_start && PLANNING_STATUSES.has(account.status)
    ? Math.max(MINUTE_MS, Date.parse(item.expected_start) - now)
    : null;

export type FacetValueType =
  | { facet: typeof CampaignFacet.STATE; value: CampaignState }
  | { facet: typeof CampaignFacet.REASON; value: QueueReason }
  | { facet: typeof CampaignFacet.LINK; value: LinkFacet }
  | PlatformFacetValueType;

export const facetKey = (option: FacetValueType): string =>
  `${option.facet}${FACET_SEPARATOR}${option.value}`;

const FACET_VALUES: readonly FacetValueType[] = [
  ...CAMPAIGN_STATES.map((value): FacetValueType => ({
    facet: CampaignFacet.STATE,
    value,
  })),
  ...Object.values(QueueReason).map((value): FacetValueType => ({
    facet: CampaignFacet.REASON,
    value,
  })),
  ...Object.values(LinkFacet).map((value): FacetValueType => ({
    facet: CampaignFacet.LINK,
    value,
  })),
  ...PLATFORM_FACET_VALUES,
];

export const FACET_KEYS: readonly string[] = FACET_VALUES.map(facetKey);

// ! The core's rule (`Campaign::link_standing`): the platform leaves the link unknown on a campaign
// the account never started, when no other campaign of its category tells. A queue row brings its
// own state.
export const linkFacet = (
  campaign: CampaignType,
  linked: boolean | null | undefined = campaign.linked,
): LinkFacet => {
  if (!campaignLinkRanked(campaign)) {
    return LinkFacet.NO_LINK;
  }

  if (linked === undefined || linked === null) {
    return LinkFacet.UNKNOWN;
  }

  return linked ? LinkFacet.LINKED : LinkFacet.NOT_LINKED;
};

export const campaignFacets = (entry: AccountCampaignType): FacetValueType[] => {
  const facets: FacetValueType[] = [
    { facet: CampaignFacet.STATE, value: entry.state },
    { facet: CampaignFacet.LINK, value: linkFacet(entry.campaign) },
    ...platformFacets(entry),
  ];

  if (entry.queued) {
    facets.push({ facet: CampaignFacet.REASON, value: entry.queued.reason });
  }

  return facets;
};

export const facetOptions = (entries: readonly AccountCampaignType[]): FacetValueType[] => {
  const present = new Set(entries.flatMap((entry) => campaignFacets(entry).map(facetKey)));

  return FACET_VALUES.filter((option) => present.has(facetKey(option)));
};

// ! Values of one facet widen the choice, facets narrow it: a campaign shows when each of its facets keeps one value ticked.
export const facetsShown = (entry: AccountCampaignType, hidden: ReadonlySet<string>): boolean => {
  const values = campaignFacets(entry);

  return CAMPAIGN_FACETS.every((facet) => {
    const own = values.filter((value) => value.facet === facet);

    return own.length === 0 || own.some((value) => !hidden.has(facetKey(value)));
  });
};

// ! What a counter and a list agree on showing: the same search and facet filters, nothing raw.
export const visibleCampaigns = (
  entries: readonly AccountCampaignType[],
  needle: string,
  hidden: ReadonlySet<string>,
): AccountCampaignType[] =>
  entries.filter((entry) => campaignMatches(entry.campaign, needle) && facetsShown(entry, hidden));

export const visibleGroups = (
  groups: CampaignGroupsType,
  query: string,
  hidden: readonly string[],
): CampaignGroupsType => {
  const needle = normalizeSearch(query);
  const off = new Set(hidden);
  const visible = (group: CampaignGroup): AccountCampaignType[] =>
    visibleCampaigns(groups[group], needle, off);

  return {
    [CampaignGroup.TO_MINE]: visible(CampaignGroup.TO_MINE),
    [CampaignGroup.BLOCKED]: visible(CampaignGroup.BLOCKED),
  };
};
