import { number } from "./format.utils";
import { t } from "./i18n/i18n.svelte";
import { IconName } from "./icons.constants";
import { strong } from "./text.utils";
import { BadgeMeaning } from "./badge-meanings.constants";

// ! One look per meaning: every badge that says the same thing reads its text, meaning and icon here.
export type BadgeViewType = {
  text: () => string;
  meaning: BadgeMeaning;
  icon?: IconName;
  hint?: () => string;
};

export const READY_VIEW = {
  text: () => t.reward_state_ready(),
  meaning: BadgeMeaning.NEW,
  icon: IconName.GIFT,
  hint: () => t.badge_hint_ready(),
} satisfies BadgeViewType;

export const CLAIMED_VIEW = {
  text: () => t.reward_state_claimed(),
  meaning: BadgeMeaning.DONE,
  icon: IconName.CHECK,
  hint: () => t.badge_hint_claimed(),
} satisfies BadgeViewType;

export const OWNED_VIEW = {
  text: () => t.reward_state_owned(),
  meaning: BadgeMeaning.DONE,
  icon: IconName.CHECK,
  hint: () => t.badge_hint_owned(),
} satisfies BadgeViewType;

export const MINING_VIEW = {
  text: () => t.queue_mining(),
  meaning: BadgeMeaning.ACTIVE,
  icon: IconName.PLAY,
  hint: () => t.badge_hint_queue_mining(),
} satisfies BadgeViewType;

// ! A campaign's reward, its minutes all watched.
export const REWARD_DONE_VIEW = {
  text: () => t.progress_done(),
  meaning: BadgeMeaning.DONE,
  icon: IconName.CHECK,
} satisfies BadgeViewType;

// ! A campaign's reward neither done nor farmed right now.
export const REWARD_WAITING_VIEW = {
  text: () => t.reward_state_waiting(),
  meaning: BadgeMeaning.PENDING,
  icon: IconName.CLOCK,
} satisfies BadgeViewType;

// ! Its hint names the retry time, so each place builds it.
export const SET_ASIDE_VIEW = {
  text: () => t.badge_progress_set_aside(),
  meaning: BadgeMeaning.ATTENTION,
  icon: IconName.CLOCK,
} satisfies BadgeViewType;

export const NOT_MINABLE_VIEW = {
  text: () => t.quest_not_minable(),
  meaning: BadgeMeaning.OFF,
  hint: () => t.badge_hint_quest_not_minable(),
} satisfies BadgeViewType;

export const EVOLUTION_OFF_VIEW = {
  text: () => t.badge_evolution_off(),
  meaning: BadgeMeaning.OFF,
  icon: IconName.SETTINGS,
  hint: () => t.badge_hint_evolution_off({ setting: strong(t.badges_evolutions_title()) }),
} satisfies BadgeViewType;

export const EQUIP_REFUSED_VIEW = {
  text: () => t.badge_equip_refused(),
  meaning: BadgeMeaning.ERROR,
  icon: IconName.LOCK,
  hint: () => t.badge_hint_equip_refused(),
} satisfies BadgeViewType;

// ! Its hint names where the choice was made, so each place builds it.
export const IGNORED_VIEW = {
  text: () => t.reward_ignored(),
  meaning: BadgeMeaning.OFF,
  icon: IconName.EYE_OFF,
} satisfies BadgeViewType;

export const NOT_PINNED_VIEW = {
  text: () => t.pin_not_pinned(),
  meaning: BadgeMeaning.OFF,
  icon: IconName.PIN,
} satisfies BadgeViewType;

export const NOT_LINKED_VIEW = {
  text: () => t.dashboard_not_linked(),
  meaning: BadgeMeaning.ATTENTION,
  icon: IconName.ALERT,
  hint: () => t.badge_hint_not_linked(),
} satisfies BadgeViewType;

// ! A campaign neither the catalogue nor the account knows anymore: never its raw id.
export const UNKNOWN_CAMPAIGN_VIEW = {
  text: () => t.campaign_unknown(),
  meaning: BadgeMeaning.ATTENTION,
  icon: IconName.HELP,
  hint: () => t.badge_hint_campaign_unknown(),
} satisfies BadgeViewType;

export const LINK_UNKNOWN_VIEW = {
  text: () => t.badge_link_unknown(),
  meaning: BadgeMeaning.LABEL,
  icon: IconName.HELP,
  hint: () => t.badge_hint_link_unknown(),
} satisfies BadgeViewType;

// ! How many subscriptions, once it takes more than one.
export const subRequiredText = (count: number): string =>
  count > 1
    ? t.campaign_progress_subs_required({ count, formattedCount: strong(number(count)) })
    : t.campaign_progress_sub_required();

export const subRequiredView = (count: number): BadgeViewType => ({
  text: () => subRequiredText(count),
  meaning: BadgeMeaning.ATTENTION,
  icon: IconName.ALERT,
  hint: () => t.badge_hint_sub_only(),
});

export const NEW_VIEW = {
  text: () => t.catalogue_new(),
  meaning: BadgeMeaning.NEW,
} satisfies BadgeViewType;
