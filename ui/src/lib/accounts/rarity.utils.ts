import { BadgeMeaning } from "../badge-meanings.constants";
import { t } from "../i18n/i18n.svelte";

// ! Kick's own six collectible tiers (a challenge claim's `winner.rarity`),
// lowest to highest; an unknown value is never shown.
export const RARITY_ORDER = ["common", "uncommon", "rare", "epic", "legendary", "mythic"] as const;

export type Rarity = (typeof RARITY_ORDER)[number];

export const isRarity = (value: string | null | undefined): value is Rarity =>
  RARITY_ORDER.some((rarity) => rarity === value);

export const RARITY_LABELS: Record<Rarity, () => string> = {
  common: () => t.rarity_common(),
  uncommon: () => t.rarity_uncommon(),
  rare: () => t.rarity_rare(),
  epic: () => t.rarity_epic(),
  legendary: () => t.rarity_legendary(),
  mythic: () => t.rarity_mythic(),
};

export const RARITY_MEANINGS: Record<Rarity, BadgeMeaning> = {
  common: BadgeMeaning.LABEL,
  uncommon: BadgeMeaning.LABEL,
  rare: BadgeMeaning.LABEL,
  epic: BadgeMeaning.LABEL,
  legendary: BadgeMeaning.LABEL,
  mythic: BadgeMeaning.LABEL,
};
