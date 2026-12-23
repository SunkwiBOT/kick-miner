import type { AccountSettingsType } from "../bindings/AccountSettingsType";
import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import type { CampaignType } from "../bindings/CampaignType";
import type { CategoryEntryType } from "../bindings/CategoryEntryType";
import type { ExclusionSide } from "../bindings/ExclusionSide";
import type { FarmSettingsType } from "../bindings/FarmSettingsType";
import { campaignOf } from "../catalogue/catalogue.svelte";
import { categoryEntryKey, categoryKeysLike, sameCategory } from "../catalogue/categories.utils";
import { accountChange, campaignChange, changedWhenSaved } from "../state/bulk.svelte";
import { updateAccountSettings } from "../state/account-settings.svelte";
import { ChangeKind, ToastKind } from "../state/state.constants";
import { toast } from "../state/toasts";
import { t } from "../i18n/i18n.svelte";
import { campaignNeedsLink, pinnedUnlinkedText } from "../../platform/campaigns";
import {
  excludedCategories,
  excludedWords,
  sameWord,
  setCategorySides,
  setWordSides,
} from "./exclusions.utils";
import {
  miningOrder,
  moveLike,
  pinnedPrefix,
  placeOf,
  setCampaignIgnoredIn,
  setCampaignPinnedIn,
  setDropIgnoredIn,
} from "./changes.utils";
import type { IgnoredType } from "./drops.utils";

const saveFarm = (
  account: AccountSnapshotType,
  mutate: (farm: FarmSettingsType) => void,
): Promise<boolean> => updateAccountSettings(account.id, (settings) => mutate(settings.farm));

export const editPriorityCategories = (
  account: AccountSnapshotType,
  next: CategoryEntryType[],
): void => {
  const before = account.settings.farm.priority_categories;
  const added = next.filter((entry) => !before.some((other) => sameCategory(other, entry)));
  const removed = before.filter((entry) => !next.some((other) => sameCategory(other, entry)));

  void changedWhenSaved(
    saveFarm(account, (farm) => (farm.priority_categories = next)),
    account.id,
    accountChange(ChangeKind.SETTINGS),
    (settings) => {
      const current = settings.farm.priority_categories;

      settings.farm.priority_categories = [
        ...current.filter((entry) => !removed.some((other) => sameCategory(other, entry))),
        ...added.filter((entry) => !current.some((other) => sameCategory(other, entry))),
      ];
    },
  );
};

// ! A list of one side's categories or words: each one added turns that side on, each one gone
// turns it off; only these changes go to the other accounts.
const editSideList = <T>(
  account: AccountSnapshotType,
  before: T[],
  next: T[],
  same: (a: T, b: T) => boolean,
  set: (settings: AccountSettingsType, item: T, on: boolean) => void,
): void => {
  const added = next.filter((item) => !before.some((other) => same(other, item)));
  const removed = before.filter((item) => !next.some((other) => same(other, item)));
  const apply = (settings: AccountSettingsType): void => {
    for (const item of added) {
      set(settings, item, true);
    }

    for (const item of removed) {
      set(settings, item, false);
    }
  };

  void changedWhenSaved(
    updateAccountSettings(account.id, apply),
    account.id,
    accountChange(ChangeKind.SETTINGS),
    apply,
  );
};

export const editExcludedCategories = (
  account: AccountSnapshotType,
  sides: readonly ExclusionSide[],
  next: CategoryEntryType[],
): void =>
  editSideList(
    account,
    excludedCategories(account.settings.exclusions, sides),
    next,
    sameCategory,
    (settings, category, on) => setCategorySides(settings.exclusions, category, sides, on),
  );

export const editExcludedWords = (
  account: AccountSnapshotType,
  sides: readonly ExclusionSide[],
  next: string[],
): void =>
  editSideList(
    account,
    excludedWords(account.settings.exclusions, sides),
    next,
    sameWord,
    (settings, word, on) => setWordSides(settings.exclusions, word, sides, on),
  );

// ! Once, as it is pinned: it will be farmed whatever its row, its Drops still wait for the link.
export const warnPinnedUnlinked = (campaign: CampaignType | undefined): void => {
  if (campaign?.linked === false && campaignNeedsLink(campaign)) {
    toast(ToastKind.INFO, t.link_problem_title(), { description: pinnedUnlinkedText() });
  }
};

export const setPinned = (
  account: AccountSnapshotType,
  campaignId: string,
  name: string,
  pinned: boolean,
): void => {
  const apply = (settings: AccountSettingsType): void =>
    setCampaignPinnedIn(settings, campaignId, pinned);

  void changedWhenSaved(
    updateAccountSettings(account.id, apply),
    account.id,
    campaignChange(
      pinned ? ChangeKind.SELECTED : ChangeKind.UNSELECTED,
      name,
      campaignOf(account, campaignId),
    ),
    apply,
  );

  if (pinned) {
    warnPinnedUnlinked(campaignOf(account, campaignId));
  }
};

export const movePriorityCategory = (
  account: AccountSnapshotType,
  list: CategoryEntryType[],
  moved: CategoryEntryType,
): void => {
  const place = placeOf(list.map(categoryEntryKey), categoryEntryKey(moved));

  void changedWhenSaved(
    saveFarm(account, (farm) => (farm.priority_categories = list)),
    account.id,
    accountChange(ChangeKind.SETTINGS),
    (settings) => {
      const current = settings.farm.priority_categories;
      const keys = categoryKeysLike(current, list);
      const next = moveLike(keys, categoryEntryKey(moved), place);

      if (next) {
        const byKey = new Map(current.map((entry, index) => [keys[index], entry]));

        settings.farm.priority_categories = next.flatMap((key) => byKey.get(key) ?? []);
      }
    },
  );
};

const reorderCampaigns = (account: AccountSnapshotType, order: string[], id: string): void => {
  const place = placeOf(order, id);

  const campaign = campaignOf(account, id);

  void changedWhenSaved(
    saveFarm(account, (farm) => {
      farm.campaign_order = pinnedPrefix(order, [...farm.campaign_order, id]);
    }),
    account.id,
    campaignChange(
      ChangeKind.CAMPAIGN_MOVED,
      campaign?.name ?? account.queue.find((item) => item.campaign_id === id)?.name ?? "",
      campaign,
    ),
    (settings, target) => {
      const next = moveLike(miningOrder(settings, target), id, place);

      if (next) {
        settings.farm.campaign_order = pinnedPrefix(next, [...settings.farm.campaign_order, id]);
      }
    },
  );
};

// ! A move inside a part of the order lands in the whole order beside the same neighbour, keeping campaigns pinned outside that part.
export const reorderWithin = (account: AccountSnapshotType, part: string[], id: string): void => {
  const whole = miningOrder(account.settings, account);
  const rest = [...whole, ...part.filter((other) => !whole.includes(other))].filter(
    (other) => other !== id,
  );
  const at = part.indexOf(id);
  const index = at + 1 < part.length ? rest.indexOf(part[at + 1]) : rest.indexOf(part[at - 1]) + 1;

  rest.splice(index, 0, id);
  reorderCampaigns(account, rest, id);
};

export const resetQueue = (account: AccountSnapshotType): void => {
  void changedWhenSaved(
    saveFarm(account, (farm) => (farm.campaign_order = [])),
    account.id,
    accountChange(ChangeKind.ORDER_RESET),
    (settings) => (settings.farm.campaign_order = []),
  );
};

export const setIgnored = (
  account: AccountSnapshotType,
  item: IgnoredType,
  ignored: boolean,
): void => {
  const apply = (settings: AccountSettingsType): void =>
    item.drop
      ? setDropIgnoredIn(settings, item.id, ignored, item.campaign?.id)
      : setCampaignIgnoredIn(settings, item.id, ignored);

  void changedWhenSaved(
    updateAccountSettings(account.id, apply),
    account.id,
    campaignChange(ignored ? ChangeKind.IGNORED : ChangeKind.UNIGNORED, item.name, item.campaign),
    apply,
  );
};
