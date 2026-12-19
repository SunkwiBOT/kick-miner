import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import type { CampaignType } from "../bindings/CampaignType";
import type { CategoryEntryType } from "../bindings/CategoryEntryType";
import { ExclusionList } from "../bindings/ExclusionList";
import type { ExclusionSidesType } from "../bindings/ExclusionSidesType";
import { IgnoredKind } from "../bindings/IgnoredKind";
import { campaignArtUrl } from "../catalogue/campaign.utils";
import { campaignOf, campaignsOf } from "../catalogue/catalogue.svelte";
import { categoryEntryKey } from "../catalogue/categories.utils";
import { t } from "../i18n/i18n.svelte";
import type { ExclusionRefType } from "./exclusion-edits";

// ! One row of the exclusion modules: what it is, what it is for, and the sides it is on.
export type ExclusionRowType = {
  key: string;
  ref: ExclusionRefType;
  name: string;
  // ! No name is known: the row reads « campaign not found », never an id.
  unknown: boolean;
  sides: ExclusionSidesType;
  image: string | undefined;
  kind: IgnoredKind | null;
  // ! The game an ignored campaign, item or badge is for, and the campaign of an item or badge.
  game: (CategoryEntryType & { slug?: string }) | null;
  campaign: CampaignType | null;
};

export type ExclusionModulesType = {
  ignored: ExclusionRowType[];
  categories: ExclusionRowType[];
  words: ExclusionRowType[];
};

const campaignHolding = (account: AccountSnapshotType, id: string): CampaignType | undefined =>
  campaignsOf(account).find((campaign) => campaign.drops.some((drop) => drop.id === id));

export const exclusionRows = (account: AccountSnapshotType): ExclusionModulesType => {
  const { exclusions } = account.settings;

  return {
    ignored: exclusions.ignored.map((entry): ExclusionRowType => {
      const own = entry.kind === IgnoredKind.CAMPAIGN;
      const campaign =
        (own
          ? campaignOf(account, entry.id)
          : ((entry.campaign_id ? campaignOf(account, entry.campaign_id) : undefined) ??
            campaignHolding(account, entry.id))) ?? null;
      const drop = own ? undefined : campaign?.drops.find((item) => item.id === entry.id);
      const name = (own ? campaign?.name : drop?.name) ?? entry.name ?? "";

      return {
        key: `${entry.kind}:${entry.id}`,
        ref: { list: ExclusionList.IGNORED, entry },
        name,
        unknown: name === "",
        sides: entry.sides,
        image: drop?.benefits.at(0)?.image_url ?? (campaign ? campaignArtUrl(campaign) : undefined),
        kind: entry.kind,
        game: campaign?.category ?? entry.category ?? null,
        campaign: own ? null : campaign,
      };
    }),
    categories: exclusions.categories.map((entry): ExclusionRowType => ({
      key: `category:${categoryEntryKey(entry.category)}`,
      ref: { list: ExclusionList.CATEGORY, category: entry.category },
      name: entry.category.name,
      unknown: false,
      sides: entry.sides,
      image: entry.category.box_art_url,
      kind: null,
      game: null,
      campaign: null,
    })),
    words: exclusions.words.map((entry): ExclusionRowType => ({
      key: `word:${entry.word.toLowerCase()}`,
      ref: { list: ExclusionList.WORD, word: entry.word },
      name: entry.word,
      unknown: false,
      sides: entry.sides,
      image: undefined,
      kind: null,
      game: null,
      campaign: null,
    })),
  };
};

// ! A word reads between the language's quotes, a campaign no name is known for as not found.
export const exclusionName = (row: ExclusionRowType): string =>
  row.unknown
    ? t.campaign_unknown()
    : row.ref.list === ExclusionList.WORD
      ? `"${row.name}"`
      : row.name;
