import { BadgeMeaning } from "../lib/badge-meanings.constants";
import type { ExclusionSideViewType, SidedExclusionList } from "../lib/accounts/exclusions.utils";
import { ExclusionList } from "../lib/bindings/ExclusionList";
import { ExclusionSide } from "../lib/bindings/ExclusionSide";
import type { ExclusionSidesType } from "../lib/bindings/ExclusionSidesType";
import { IgnoredKind } from "../lib/bindings/IgnoredKind";
import { locale, t } from "../lib/i18n/i18n.svelte";
import { IconName } from "../lib/icons.constants";

// ! Kick has no badges: an exclusion keeps a campaign out of the Drops, a channel out of the
// channel points, or both.
export const PLATFORM_EXCLUSION_SIDES: readonly ExclusionSideViewType[] = [
  {
    side: ExclusionSide.DROPS,
    key: "drops",
    icon: IconName.GIFT,
    label: () => t.exclusions_side_drops(),
    removeLabel: () => t.exclusions_remove_from_drops(),
  },
  {
    side: ExclusionSide.CHANNEL_POINTS,
    key: "channel_points",
    icon: IconName.CHANNEL_POINTS,
    label: () => t.exclusions_side_channel_points(),
    removeLabel: () => t.exclusions_remove_from_channel_points(),
  },
];

// ! The side an ignored reward stops itself on; its other side acts on the rest of its campaign.
export const IGNORED_OWN_SIDE: Partial<Record<IgnoredKind, ExclusionSide>> = {
  [IgnoredKind.DROP]: ExclusionSide.DROPS,
};

export const IGNORED_KIND_LABELS: Record<IgnoredKind, () => string> = {
  [IgnoredKind.CAMPAIGN]: () => t.exclusions_kind_campaign(),
  [IgnoredKind.DROP]: () => t.exclusions_kind_drop(),
};

// ! A type wears its own colour, as everywhere.
export const IGNORED_KIND_MEANINGS: Record<IgnoredKind, BadgeMeaning> = {
  [IgnoredKind.CAMPAIGN]: BadgeMeaning.LABEL,
  [IgnoredKind.DROP]: BadgeMeaning.DROPS,
};

// ! What the « Drops » pages turn on when they add an entry; the « Channel points » page turns
// its own side on.
export const CAMPAIGN_PAGE_SIDES: readonly ExclusionSide[] = [ExclusionSide.DROPS];

export const CHANNEL_POINTS_PAGE_SIDES: readonly ExclusionSide[] = [ExclusionSide.CHANNEL_POINTS];

type SubjectTextsType = { drops: () => string; channel: () => string };

const SUBJECTS = {
  [ExclusionList.CATEGORY]: {
    drops: () => t.exclusions_text_category_d(),
    channel: () => t.exclusions_text_category_points(),
  },
  [ExclusionList.WORD]: {
    drops: () => t.exclusions_text_word_d(),
    channel: () => t.exclusions_text_word_points(),
  },
  [IgnoredKind.CAMPAIGN]: {
    drops: () => t.exclusions_text_campaign_d(),
    channel: () => t.exclusions_text_campaign_points(),
  },
  [IgnoredKind.DROP]: {
    drops: () => t.exclusions_text_drop_d(),
    channel: () => t.exclusions_text_reward_points(),
  },
} satisfies Record<
  Exclude<SidedExclusionList, ExclusionList.IGNORED> | IgnoredKind,
  SubjectTextsType
>;

const sentence = (text: string): string =>
  `${text.charAt(0).toLocaleUpperCase(locale.current)}${text.slice(1)}`;

// ! What an entry does with the sides it is on: one sentence for each combination of its sides.
export const exclusionText = (
  list: SidedExclusionList,
  kind: IgnoredKind | null,
  sides: ExclusionSidesType,
): string => {
  const subject: SubjectTextsType =
    list === ExclusionList.IGNORED ? SUBJECTS[kind ?? IgnoredKind.CAMPAIGN] : SUBJECTS[list];
  const farmed = sides.drops ? subject.drops() : null;
  const channel = sides.channel_points ? subject.channel() : null;

  if (farmed && channel) {
    return sentence(t.exclusions_text_both({ farmed, channel }));
  }

  const part = farmed ?? channel;

  return part ? sentence(t.exclusions_text_one({ part })) : t.exclusions_text_none();
};
