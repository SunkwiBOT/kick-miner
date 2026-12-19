import { BenefitKind } from "../bindings/BenefitKind";
import { t } from "../i18n/i18n.svelte";
import { IconName } from "../icons.constants";
import { PLATFORM_REWARD_KINDS } from "../../platform/rewards";

export type RewardKindViewType = {
  icon: IconName;
  label: () => string;
  hint: () => string;
  // ! A kind that says nothing on its own (« other ») is left unnamed on a reward's tile.
  named: boolean;
};

export const REWARD_KINDS: Record<BenefitKind, RewardKindViewType> = {
  [BenefitKind.BADGE]: {
    icon: IconName.AWARD,
    label: () => t.reward_kind_badge(),
    hint: () => t.reward_kind_badge_hint(),
    named: true,
  },
  [BenefitKind.EMOTE]: {
    icon: IconName.STAR_FILLED,
    label: () => t.reward_kind_emote(),
    hint: () => t.reward_kind_emote_hint(),
    named: true,
  },
  [BenefitKind.IN_GAME_ITEM]: {
    icon: IconName.PACKAGE,
    label: () => t.reward_kind_item(),
    hint: () => t.reward_kind_item_hint(),
    named: true,
  },
  ...PLATFORM_REWARD_KINDS,
};

export const rewardKindName = (kind: BenefitKind): string | null => {
  const view = REWARD_KINDS[kind];

  return view.named ? view.label() : null;
};
