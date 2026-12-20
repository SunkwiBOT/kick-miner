import { AccountStatus } from "../bindings/AccountStatus";
import { LeftOutReason } from "../bindings/LeftOutReason";
import { RouteParam } from "../state/routes.constants";
import type { FilterGroupType, TabGroupType } from "../state/tabs.utils";
import {
  PLATFORM_CAMPAIGN_FACETS,
  PLATFORM_CAMPAIGN_STATES,
  PLATFORM_LEFT_OUT_STATES,
  PLATFORM_STATE_AFTER,
  PLATFORM_STATE_GROUPS,
} from "../../platform/campaign-states";

export const CampaignGroup = {
  TO_MINE: "TO_MINE",
  BLOCKED: "BLOCKED",
} as const;
export type CampaignGroup = (typeof CampaignGroup)[keyof typeof CampaignGroup];

export const CAMPAIGN_GROUPS: readonly CampaignGroup[] = [
  CampaignGroup.TO_MINE,
  CampaignGroup.BLOCKED,
];

export const CAMPAIGN_GROUP_PARAM: TabGroupType<CampaignGroup> = {
  param: RouteParam.GROUP,
  slugs: {
    [CampaignGroup.TO_MINE]: "to-mine",
    [CampaignGroup.BLOCKED]: "blocked",
  },
};

// ! The campaigns' facets a list shows (each a `facetKey`), every one when absent.
export const CAMPAIGN_FACET_FILTER: FilterGroupType<string> = {
  param: RouteParam.FACET,
  slug: (key) => key.toLowerCase(),
};

const SHARED_CAMPAIGN_STATES = {
  MINING: "MINING",
  QUEUED: "QUEUED",
  NO_LIVE_CHANNEL: "NO_LIVE_CHANNEL",
  SET_ASIDE: "SET_ASIDE",
  CLAIMED_LINKED: "CLAIMED_LINKED",
  CLAIMED: "CLAIMED",
  DONE: "DONE",
  DONE_NOT_LINKED: "DONE_NOT_LINKED",
  CLAIM_FAILED: "CLAIM_FAILED",
  IGNORED: "IGNORED",
  FILTERED: "FILTERED",
  WAITING: "WAITING",
  UNFINISHABLE: "UNFINISHABLE",
  NOT_PINNED: "NOT_PINNED",
  NOT_LINKED: "NOT_LINKED",
  ROW_OFF: "ROW_OFF",
  MASTER_OFF: "MASTER_OFF",
  NOT_ACTIVE: "NOT_ACTIVE",
} as const;

export const CampaignState = { ...SHARED_CAMPAIGN_STATES, ...PLATFORM_CAMPAIGN_STATES } as const;
export type CampaignState = (typeof CampaignState)[keyof typeof CampaignState];

export type PlatformCampaignState =
  (typeof PLATFORM_CAMPAIGN_STATES)[keyof typeof PLATFORM_CAMPAIGN_STATES];

const PLATFORM_AFTER: Record<PlatformCampaignState, CampaignState> = PLATFORM_STATE_AFTER;

// ! The filters' order: each platform state right after the one it names.
export const CAMPAIGN_STATES: readonly CampaignState[] = Object.values<PlatformCampaignState>(
  PLATFORM_CAMPAIGN_STATES,
).reduce<CampaignState[]>((order, state) => {
  order.splice(order.indexOf(PLATFORM_AFTER[state]) + 1, 0, state);

  return order;
}, Object.values(SHARED_CAMPAIGN_STATES));

// ! A state missing here (the campaign is done, claimed or the platform already credited the reward
// from elsewhere) has nothing left to action: left out of every group, named instead in the
// account's own Inventory (and, for a badge, its Collection).
const SHARED_STATE_GROUPS: Partial<Record<keyof typeof SHARED_CAMPAIGN_STATES, CampaignGroup>> = {
  [CampaignState.MINING]: CampaignGroup.TO_MINE,
  [CampaignState.QUEUED]: CampaignGroup.TO_MINE,
  [CampaignState.NO_LIVE_CHANNEL]: CampaignGroup.TO_MINE,
  [CampaignState.SET_ASIDE]: CampaignGroup.TO_MINE,
  [CampaignState.IGNORED]: CampaignGroup.BLOCKED,
  [CampaignState.FILTERED]: CampaignGroup.BLOCKED,
  [CampaignState.WAITING]: CampaignGroup.BLOCKED,
  [CampaignState.UNFINISHABLE]: CampaignGroup.BLOCKED,
  [CampaignState.NOT_PINNED]: CampaignGroup.BLOCKED,
  [CampaignState.NOT_LINKED]: CampaignGroup.BLOCKED,
  [CampaignState.ROW_OFF]: CampaignGroup.BLOCKED,
  [CampaignState.MASTER_OFF]: CampaignGroup.BLOCKED,
  [CampaignState.NOT_ACTIVE]: CampaignGroup.BLOCKED,
};

export const STATE_GROUPS: Partial<Record<CampaignState, CampaignGroup>> = {
  ...SHARED_STATE_GROUPS,
  ...PLATFORM_STATE_GROUPS,
};

// ! `FINISHED` alone needs the rewards themselves to say how the campaign ended.
export const LEFT_OUT_STATES: Record<
  Exclude<LeftOutReason, LeftOutReason.FINISHED>,
  CampaignState
> = {
  [LeftOutReason.NOT_ACTIVE]: CampaignState.NOT_ACTIVE,
  [LeftOutReason.IGNORED]: CampaignState.IGNORED,
  [LeftOutReason.FILTERED]: CampaignState.FILTERED,
  [LeftOutReason.WAITING]: CampaignState.WAITING,
  [LeftOutReason.UNFINISHABLE]: CampaignState.UNFINISHABLE,
  [LeftOutReason.NOT_PINNED]: CampaignState.NOT_PINNED,
  [LeftOutReason.NOT_LINKED]: CampaignState.NOT_LINKED,
  [LeftOutReason.ROW_OFF]: CampaignState.ROW_OFF,
  [LeftOutReason.MASTER_OFF]: CampaignState.MASTER_OFF,
  ...PLATFORM_LEFT_OUT_STATES,
};

// ! The queue is planned only while the account runs: otherwise its expected starts are stale.
export const PLANNING_STATUSES: ReadonlySet<AccountStatus> = new Set([
  AccountStatus.STARTING,
  AccountStatus.MINING,
  AccountStatus.IDLE,
]);

export const CampaignFacet = {
  STATE: "STATE",
  REASON: "REASON",
  LINK: "LINK",
  ...PLATFORM_CAMPAIGN_FACETS,
} as const;
export type CampaignFacet = (typeof CampaignFacet)[keyof typeof CampaignFacet];

export type PlatformCampaignFacet =
  (typeof PLATFORM_CAMPAIGN_FACETS)[keyof typeof PLATFORM_CAMPAIGN_FACETS];

export const CAMPAIGN_FACETS: readonly CampaignFacet[] = Object.values(CampaignFacet);

// ! In the core's "linked first" rank order (`Campaign::link_standing`), a campaign without a link last.
export enum LinkFacet {
  LINKED = "LINKED",
  UNKNOWN = "UNKNOWN",
  NOT_LINKED = "NOT_LINKED",
  NO_LINK = "NO_LINK",
}

export const FACET_SEPARATOR = ":";
