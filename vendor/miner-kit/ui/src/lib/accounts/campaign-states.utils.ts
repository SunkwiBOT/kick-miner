import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import type { CampaignType } from "../bindings/CampaignType";
import { LeftOutReason } from "../bindings/LeftOutReason";
import type { QueueItemType } from "../bindings/QueueItemType";
import { QueueReason } from "../bindings/QueueReason";
import {
  CLAIMED_VIEW,
  IGNORED_VIEW,
  LINK_UNKNOWN_VIEW,
  MINING_VIEW,
  NOT_LINKED_VIEW,
  NOT_PINNED_VIEW,
  SET_ASIDE_VIEW,
} from "../badge-views.constants";
import {
  dropsKeptOutUnlinked,
  PLATFORM_FACET_TITLES,
  PLATFORM_STATE_VIEWS,
  platformFacetLabel,
} from "../../platform/campaign-views";
import { rewardPicture } from "../catalogue/campaign-picture.utils";
import { minesCampaign } from "../catalogue/campaign-progress.utils";
import { campaignNeedsLink, pinnedUnlinkedText } from "../../platform/campaigns";
import { dropDone, dropNeedsSub, dropOwned, dropWatched } from "../../platform/drops";
import { listAll, shortDuration } from "../format.utils";
import { t } from "../i18n/i18n.svelte";
import { IconName } from "../icons.constants";
import type { TimelineTagType } from "../catalogue/timeline.utils";
import { relativeTime } from "../time/time.utils";
import {
  linkMarker,
  picturedName,
  strong,
  type TextCategoryType,
  type TextLinkType,
} from "../text.utils";
import { openCampaignSheet } from "../state/sheets";
import { openFarmRow, openFarmRows } from "./farm-switches";
import { excludedByHint } from "./exclusions.utils";
import { PLATFORM_FARM_ROWS } from "../../platform/farm";
import { FarmRowKind } from "../bindings/FarmRowKind";
import type { FarmRowType } from "../bindings/FarmRowType";
import { farmRowTakes, letsPriorityPass } from "./farm.utils";
import { BadgeMeaning } from "../badge-meanings.constants";
import {
  QUEUE_REASON_HINTS,
  QUEUE_REASON_ICONS,
  QUEUE_REASON_LABELS,
  queueBlockHint,
  queueBlockLabel,
  queueMiningHint,
} from "./accounts.utils";
import {
  excludedDropIds,
  facetKey,
  QUEUE_BLOCK_STATES,
  type AccountCampaignType,
  type CampaignGroupsType,
  type FacetValueType,
} from "./campaign-groups.utils";
import {
  CAMPAIGN_GROUPS,
  CampaignFacet,
  CampaignGroup,
  CampaignState,
  LinkFacet,
  STATE_GROUPS,
} from "./campaign-groups.constants";

export type CampaignStateViewType = {
  text: string;
  meaning: BadgeMeaning;
  icon: IconName;
  hint: string;
  links?: TextLinkType[];
  categories?: TextCategoryType[];
};

const unlinkedRow = (account: AccountSnapshotType, holds: (row: FarmRowType) => boolean): boolean =>
  account.settings.farm.rows.some((row) => row.kind === FarmRowKind.UNLINKED && holds(row));

// ! `text` names the state; given the campaign, it may say more about it (how many subscriptions).
export type StateViewType = {
  text: (entry?: AccountCampaignType) => string;
  meaning: BadgeMeaning;
  icon: IconName;
  hint: (entry: AccountCampaignType, now: number) => string;
  // ! What its hint names with a picture, in order.
  categories?: (entry: AccountCampaignType) => TextCategoryType[];
};

const rowName = (row: FarmRowKind): string => strong(PLATFORM_FARM_ROWS[row].label());

const notPinnedHint = (row: FarmRowKind | undefined): string =>
  row ? t.pin_hint_row_pinned_only({ row: rowName(row) }) : t.pin_hint_not_pinned();

const STATE_VIEWS: Record<CampaignState, StateViewType> = {
  [CampaignState.MINING]: MINING_VIEW,
  [CampaignState.QUEUED]: {
    text: () => t.dashboard_queue_blocked_one_campaign_at_a_time(),
    meaning: BadgeMeaning.PENDING,
    icon: IconName.LIST_ORDERED,
    hint: () => t.badge_hint_blocked_one_at_a_time(),
  },
  [CampaignState.NO_LIVE_CHANNEL]: {
    text: () => t.dashboard_queue_blocked_no_live_channel(),
    meaning: BadgeMeaning.ATTENTION,
    icon: IconName.RADIO,
    hint: () => t.badge_hint_blocked_no_live(),
  },
  [CampaignState.SET_ASIDE]: {
    ...SET_ASIDE_VIEW,
    hint: (entry, now) =>
      t.badge_hint_blocked_set_aside({
        retryTime: strong(relativeTime(entry.queued?.set_aside_until, now)),
      }),
  },
  [CampaignState.CLAIMED_LINKED]: {
    text: () => t.campaign_state_claimed_linked(),
    meaning: BadgeMeaning.DONE,
    icon: IconName.LINK,
    hint: () => t.badge_hint_claimed(),
  },
  [CampaignState.CLAIMED]: CLAIMED_VIEW,
  [CampaignState.DONE]: {
    text: () => t.campaign_state_done(),
    meaning: BadgeMeaning.NEW,
    icon: IconName.GIFT,
    hint: () => t.badge_hint_ready(),
  },
  [CampaignState.DONE_NOT_LINKED]: {
    text: () => t.campaign_state_done_not_linked(),
    meaning: BadgeMeaning.ATTENTION,
    icon: IconName.ALERT,
    hint: () => t.badge_hint_not_linked(),
  },
  [CampaignState.CLAIM_FAILED]: {
    text: () => t.campaign_state_claim_failed(),
    meaning: BadgeMeaning.ERROR,
    icon: IconName.ALERT,
    hint: () => t.campaign_hint_claim_failed({ journal: strong(t.nav_history()) }),
  },
  [CampaignState.IGNORED]: {
    ...IGNORED_VIEW,
    hint: (entry) =>
      entry.excludedBy
        ? excludedByHint(entry.excludedBy)
        : t.campaign_hint_ignored({ tab: strong(t.drops_tab_priorities_exclusions()) }),
  },
  [CampaignState.FILTERED]: {
    text: () => t.campaign_state_filtered(),
    meaning: BadgeMeaning.OFF,
    icon: IconName.EYE_OFF,
    hint: (entry) =>
      entry.excludedBy
        ? excludedByHint(entry.excludedBy)
        : t.campaign_hint_filtered({ setting: strong(t.settings_section_account_exclusions()) }),
  },
  [CampaignState.WAITING]: {
    text: () => t.campaign_state_waiting(),
    meaning: BadgeMeaning.PENDING,
    icon: IconName.CLOCK,
    hint: () => t.campaign_hint_waiting(),
  },
  [CampaignState.UNFINISHABLE]: {
    text: () => t.campaign_state_unfinishable(),
    meaning: BadgeMeaning.OFF,
    icon: IconName.CLOCK,
    hint: () =>
      t.campaign_hint_unfinishable({ setting: strong(t.account_drops_skip_unfinishable()) }),
  },
  [CampaignState.NOT_PINNED]: {
    ...NOT_PINNED_VIEW,
    hint: (entry) => notPinnedHint(entry.row),
  },
  [CampaignState.NOT_LINKED]: {
    ...NOT_LINKED_VIEW,
    hint: () =>
      t.farm_hint_not_linked({
        row: rowName(FarmRowKind.UNLINKED),
        setting: strong(t.farm_order_title()),
      }),
  },
  [CampaignState.ROW_OFF]: {
    text: () => t.campaign_state_lane_off(),
    meaning: BadgeMeaning.OFF,
    icon: IconName.LIST_ORDERED,
    hint: ({ row }) =>
      row
        ? t.campaign_hint_row_off({ row: rowName(row), setting: strong(t.farm_order_title()) })
        : t.campaign_hint_no_row({ setting: strong(t.farm_order_title()) }),
  },
  [CampaignState.MASTER_OFF]: {
    text: () => t.farm_state_master_off(),
    meaning: BadgeMeaning.OFF,
    icon: IconName.LIST_ORDERED,
    hint: (entry) =>
      t.farm_hint_master_off({
        setting: listAll((entry.mastersOff ?? []).map((master) => strong(master.label()))),
      }),
  },
  [CampaignState.NOT_ACTIVE]: {
    text: () => t.campaign_state_not_active(),
    meaning: BadgeMeaning.PENDING,
    icon: IconName.CALENDAR,
    hint: () => t.campaign_hint_not_active(),
  },
  ...PLATFORM_STATE_VIEWS,
};

export const stateLabel = (state: CampaignState): string => STATE_VIEWS[state].text();

export const campaignStateView = (
  entry: AccountCampaignType,
  now: number,
): CampaignStateViewType => {
  const view = STATE_VIEWS[entry.state];

  return {
    text: view.text(entry),
    meaning: view.meaning,
    icon: view.icon,
    hint: view.hint(entry, now),
    categories: view.categories?.(entry),
  };
};

// ! The queue's own wording (the set-aside retry time), with the icon and meaning of the same campaign state.
export const queueStateView = (
  account: AccountSnapshotType,
  item: QueueItemType,
  now: number,
): CampaignStateViewType | null => {
  if (minesCampaign(account, item.campaign_id)) {
    const view = STATE_VIEWS[CampaignState.MINING];

    return {
      text: view.text(),
      meaning: view.meaning,
      icon: view.icon,
      hint: queueMiningHint(item),
    };
  }

  if (!item.blocked) {
    return null;
  }

  const view = STATE_VIEWS[QUEUE_BLOCK_STATES[item.blocked]];

  return {
    text: queueBlockLabel(item, now),
    meaning: view.meaning,
    icon: view.icon,
    hint: queueBlockHint(item, now),
  };
};

export const queueReasonView = (reason: QueueReason): CampaignStateViewType => ({
  text: QUEUE_REASON_LABELS[reason](),
  meaning: BadgeMeaning.LABEL,
  icon: QUEUE_REASON_ICONS[reason],
  hint: QUEUE_REASON_HINTS[reason](),
});

// ! A campaign out of the queue is blurred under its state; one in it stays clear.
export const overlaid = (state: CampaignState): boolean =>
  STATE_GROUPS[state] !== CampaignGroup.TO_MINE;

export const etaView = (startsIn: number): CampaignStateViewType => ({
  text: t.rewards_eta({ etaTime: strong(shortDuration(startsIn)) }),
  meaning: BadgeMeaning.PENDING,
  icon: IconName.CLOCK,
  hint: t.rewards_eta_hint(),
});

export const timelineTag = (
  entry: AccountCampaignType,
  startsIn: number | null,
  now: number,
): TimelineTagType => ({
  ...(startsIn === null ? campaignStateView(entry, now) : etaView(startsIn)),
  muted: overlaid(entry.state),
});

const GROUP_LABELS: Record<CampaignGroup, () => string> = {
  [CampaignGroup.TO_MINE]: () => t.rewards_tab_to_mine(),
  [CampaignGroup.BLOCKED]: () => t.rewards_tab_blocked(),
};

const GROUP_ICONS: Record<CampaignGroup, IconName> = {
  [CampaignGroup.TO_MINE]: IconName.PLAY,
  [CampaignGroup.BLOCKED]: IconName.LOCK,
};

const GROUP_EMPTY: Record<CampaignGroup, () => string> = {
  [CampaignGroup.TO_MINE]: () => t.rewards_empty_to_mine(),
  [CampaignGroup.BLOCKED]: () => t.rewards_empty_blocked(),
};

export const groupEmpty = (group: CampaignGroup): string => GROUP_EMPTY[group]();

export const groupOptions = (
  groups: CampaignGroupsType,
): { value: CampaignGroup; label: string; icon: IconName; count: number }[] =>
  CAMPAIGN_GROUPS.map((group) => ({
    value: group,
    label: GROUP_LABELS[group](),
    icon: GROUP_ICONS[group],
    count: groups[group].length,
  }));

export const groupsCount = (groups: CampaignGroupsType): number =>
  CAMPAIGN_GROUPS.reduce((sum, group) => sum + groups[group].length, 0);

const FACET_LABELS: Record<CampaignFacet, () => string> = {
  [CampaignFacet.STATE]: () => t.rewards_filter_state(),
  [CampaignFacet.REASON]: () => t.rewards_filter_reason(),
  [CampaignFacet.LINK]: () => t.rewards_filter_link(),
  ...PLATFORM_FACET_TITLES,
};

const LINK_LABELS: Record<LinkFacet, () => string> = {
  [LinkFacet.LINKED]: () => t.dashboard_linked(),
  [LinkFacet.UNKNOWN]: LINK_UNKNOWN_VIEW.text,
  [LinkFacet.NOT_LINKED]: NOT_LINKED_VIEW.text,
  [LinkFacet.NO_LINK]: () => t.rewards_link_none(),
};

const LINK_ICONS: Record<LinkFacet, IconName> = {
  [LinkFacet.LINKED]: IconName.LINK,
  [LinkFacet.UNKNOWN]: LINK_UNKNOWN_VIEW.icon,
  [LinkFacet.NOT_LINKED]: NOT_LINKED_VIEW.icon,
  [LinkFacet.NO_LINK]: IconName.CHECK,
};

const facetLabel = (option: FacetValueType): { label: string; icon?: IconName } => {
  switch (option.facet) {
    case CampaignFacet.STATE:
      return { label: stateLabel(option.value), icon: STATE_VIEWS[option.value].icon };
    case CampaignFacet.REASON:
      return { label: QUEUE_REASON_LABELS[option.value](), icon: QUEUE_REASON_ICONS[option.value] };
    case CampaignFacet.LINK:
      return { label: LINK_LABELS[option.value](), icon: LINK_ICONS[option.value] };
    default:
      return platformFacetLabel(option);
  }
};

export const filterOptions = (
  options: readonly FacetValueType[],
): { value: string; label: string; icon?: IconName; group: string }[] =>
  options.map((option) => ({
    value: facetKey(option),
    group: FACET_LABELS[option.facet](),
    ...facetLabel(option),
  }));

// ! `dropId`: the reward it is about, one finished that cannot be claimed; null for the campaign.
export type LinkNoticeType = {
  text: string;
  links: TextLinkType[];
  categories: TextCategoryType[];
  dropId: string | null;
};

// ! A campaign whose game account is not linked: its drops are only given once it is, and while
// « Unlinked categories » is off it is not farmed at all (unless placed by hand), or only for the
// other side it gives. Told until the user links it, the row's name opening that row and the
// reward's name its campaign's sheet, unless told inside that sheet (`inSheet`).
export const linkNotice = (
  account: AccountSnapshotType,
  campaign: CampaignType,
  inSheet: boolean,
): LinkNoticeType | null => {
  if (campaign.linked !== false || !campaignNeedsLink(campaign)) {
    return null;
  }

  const excluded = excludedDropIds(account);
  const waiting = campaign.drops.find(
    (drop) =>
      !excluded.has(drop.id) &&
      !dropDone(drop) &&
      !dropOwned(drop) &&
      !dropNeedsSub(drop) &&
      (drop.instance_id !== undefined || dropWatched(drop)),
  );
  const dropLinks: TextLinkType[] =
    waiting && !inSheet
      ? [
          {
            label: waiting.name,
            picture: rewardPicture(waiting),
            open: () => openCampaignSheet(campaign, account.id),
          },
        ]
      : [];
  const off = account.left_out.some(
    (item) => item.campaign_id === campaign.id && item.reason === LeftOutReason.NOT_LINKED,
  );
  const queued = account.queue.find((item) => item.campaign_id === campaign.id);
  const dropsOff =
    !off &&
    queued !== undefined &&
    queued.reason !== QueueReason.ORDERED &&
    dropsKeptOutUnlinked(queued) &&
    unlinkedRow(account, (row) => !farmRowTakes(row));
  const offArgs = {
    row: linkMarker(dropLinks.length),
    setting: linkMarker(dropLinks.length + 1),
  };
  const priority = unlinkedRow(account, letsPriorityPass);
  const offNotice = priority ? t.campaign_notice_unlinked_priority : t.campaign_notice_unlinked_off;
  const dropsNotice = priority
    ? t.campaign_notice_unlinked_priority_drops
    : t.campaign_notice_unlinked_off_drops;
  const offText = off ? offNotice(offArgs) : dropsOff ? dropsNotice(offArgs) : null;
  const links: TextLinkType[] = offText
    ? [
        ...dropLinks,
        {
          label: PLATFORM_FARM_ROWS[FarmRowKind.UNLINKED].label(),
          open: () => openFarmRow(account.id, FarmRowKind.UNLINKED),
        },
        { label: t.farm_order_title(), open: () => openFarmRows(account.id) },
      ]
    : dropLinks;

  if (waiting) {
    const categories: TextCategoryType[] = [];
    const done = t.campaign_notice_unlinked_done({
      drop: inSheet
        ? picturedName(waiting.name, rewardPicture(waiting), categories)
        : linkMarker(0),
    });

    return { text: offText ? `${done} ${offText}` : done, links, categories, dropId: waiting.id };
  }

  if (offText) {
    return { text: offText, links, categories: [], dropId: null };
  }

  if (queued && account.settings.farm.pinned_campaign_ids.includes(campaign.id)) {
    return { text: pinnedUnlinkedText(), links, categories: [], dropId: null };
  }

  return minesCampaign(account, campaign.id)
    ? { text: t.campaign_notice_unlinked_mining(), links, categories: [], dropId: null }
    : null;
};

export const linkNoticeView = (notice: LinkNoticeType): CampaignStateViewType => ({
  text: NOT_LINKED_VIEW.text(),
  meaning: NOT_LINKED_VIEW.meaning,
  icon: NOT_LINKED_VIEW.icon,
  hint: notice.text,
  links: notice.links,
  categories: notice.categories,
});

// ! What a « Not linked » or « Link unknown » badge opens: what it means for this account's
// campaign when the notice tells more than the badge.
export const linkProblemView = (
  account: AccountSnapshotType,
  campaign: CampaignType,
  link: LinkFacet,
  inSheet: boolean,
): CampaignStateViewType => {
  const unknown = link === LinkFacet.UNKNOWN;
  const notice = unknown ? null : linkNotice(account, campaign, inSheet);

  if (notice) {
    return linkNoticeView(notice);
  }

  const { text, meaning, icon, hint } = unknown ? LINK_UNKNOWN_VIEW : NOT_LINKED_VIEW;

  return { text: text(), meaning, icon, hint: hint() };
};

export const notPinnedView = (row: FarmRowKind | undefined): CampaignStateViewType => ({
  text: NOT_PINNED_VIEW.text(),
  meaning: NOT_PINNED_VIEW.meaning,
  icon: NOT_PINNED_VIEW.icon,
  hint: notPinnedHint(row),
});
