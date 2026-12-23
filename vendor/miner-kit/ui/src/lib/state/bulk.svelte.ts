import { setDropIgnoredIn } from "../accounts/changes.utils";
import type { AccountSettingsType } from "../bindings/AccountSettingsType";
import type { CampaignType } from "../bindings/CampaignType";
import type { CategoryEntryType } from "../bindings/CategoryEntryType";
import { campaignArtUrl } from "../catalogue/campaign.utils";
import { textCategory } from "../catalogue/categories.utils";
import { sameValue } from "../compare.utils";
import { number, peopleMarkers } from "../format.utils";
import { IconName } from "../icons.constants";
import { t } from "../i18n/i18n.svelte";
import { PictureKind } from "../../components/ui/picture.constants";
import {
  accountPerson,
  categoryMarker,
  linkMarker,
  personMarker,
  strong,
  type TextCategoryType,
  type TextLinkType,
  type TextPersonType,
} from "../text.utils";
import { openCampaignSheet } from "./sheets";
import { CHANGES_TO_OTHERS, offeredToOthers } from "./apply-to-others";
import { BULK_TOAST_KEY, ChangeKind, ToastKind } from "./state.constants";
import { updateAccountSettings } from "./account-settings.svelte";
import { app } from "./app.svelte";
import { type AccountChangeType, wouldChange } from "./bulk.utils";
import { toast } from "./toasts";

type BulkStateType = { open: boolean; sourceIds: string[]; changes: AccountChangeType[] };

// ! The title says what happened, fixed; the description is one sentence naming the subject once and the account(s) it applies to.
// `links`, `people` and `categories` are what `describe` marks (linkMarker(0)…, personMarker(0)…, categoryMarker(0)…); the accounts come after the people.
export type ChangeToastType = {
  kind: ChangeKind;
  describe: (accounts: number) => string;
  links?: TextLinkType[];
  people?: TextPersonType[];
  categories?: TextCategoryType[];
};

const CHANGE_TITLES: Record<ChangeKind, () => string> = {
  [ChangeKind.SETTINGS]: () => t.change_settings(),
  [ChangeKind.STREAMER_ADDED]: () => t.change_streamer_added(),
  [ChangeKind.STREAMER_EDITED]: () => t.change_streamer_edited(),
  [ChangeKind.STREAMER_GOALS]: () => t.change_streamer_edited(),
  [ChangeKind.STREAMER_REMOVED]: () => t.change_streamer_removed(),
  [ChangeKind.STREAMER_MOVED]: () => t.change_streamer_moved(),
  [ChangeKind.STREAMER_ENABLED]: () => t.change_streamer_enabled(),
  [ChangeKind.STREAMER_DISABLED]: () => t.change_streamer_disabled(),
  [ChangeKind.STREAMERS_EDITED]: () => t.change_streamers_edited(),
  [ChangeKind.STREAMERS_REMOVED]: () => t.change_streamers_removed(),
  [ChangeKind.STREAMERS_IMPORTED]: () => t.change_streamers_imported(),
  [ChangeKind.COPIED_DROPS]: () => t.change_copied_drops(),
  [ChangeKind.COPIED_POINTS]: () => t.change_copied_points(),
  [ChangeKind.CAMPAIGN_MOVED]: () => t.change_campaign_moved(),
  [ChangeKind.ORDER_RESET]: () => t.change_order_reset(),
  [ChangeKind.IGNORED]: () => t.change_ignored(),
  [ChangeKind.UNIGNORED]: () => t.change_unignored(),
  [ChangeKind.SELECTED]: () => t.change_selected(),
  [ChangeKind.UNSELECTED]: () => t.change_unselected(),
  [ChangeKind.PRIORITIZED]: () => t.change_prioritized(),
  [ChangeKind.GAME_EXCLUDED]: () => t.change_game_excluded(),
  [ChangeKind.GAMES_EXCLUDED]: () => t.exclusions_categories(),
  [ChangeKind.FARM_ROW_MOVED]: () => t.farm_change_row_moved(),
  [ChangeKind.VIEWING_RULE_MOVED]: () => t.farm_viewing_rule_moved(),
  [ChangeKind.SINGLE_PRIORITY_MOVED]: () => t.single_priority_moved(),
  [ChangeKind.SETTING_ON]: () => t.farm_change_on(),
  [ChangeKind.SETTING_OFF]: () => t.farm_change_off(),
  [ChangeKind.SETTING_VALUE]: () => t.farm_change_value(),
  [ChangeKind.EXCLUSION_ADDED]: () => t.exclusions_change_added(),
  [ChangeKind.EXCLUSION_CHANGED]: () => t.exclusions_change_changed(),
  [ChangeKind.EXCLUSION_REMOVED]: () => t.exclusions_change_removed(),
  [ChangeKind.CHOSEN_SETTING_ON]: () => t.farm_change_on(),
  [ChangeKind.CHOSEN_SETTING_OFF]: () => t.farm_change_off(),
  [ChangeKind.COPIED_SETTINGS]: () => t.change_copied_settings(),
  [ChangeKind.SETTINGS_IMPORTED]: () => t.change_settings_imported(),
};

type DetailType = (accounts: number) => string;

// ! The campaign as its toast names it: its link to the campaign's sheet, or its unknown name.
type CampaignDetailType = (campaign: string, accounts: number) => string;

export type CampaignChangeKind =
  | ChangeKind.CAMPAIGN_MOVED
  | ChangeKind.IGNORED
  | ChangeKind.UNIGNORED
  | ChangeKind.SELECTED
  | ChangeKind.UNSELECTED
  | ChangeKind.PRIORITIZED;

const CAMPAIGN_DETAILS: Record<CampaignChangeKind, CampaignDetailType> = {
  [ChangeKind.CAMPAIGN_MOVED]: (campaign, accounts) =>
    t.change_campaign_moved_detail({ campaign, account: peopleMarkers(0, accounts) }),
  [ChangeKind.IGNORED]: (campaign, accounts) =>
    t.change_ignored_detail({ campaign, account: peopleMarkers(0, accounts) }),
  [ChangeKind.UNIGNORED]: (campaign, accounts) =>
    t.change_unignored_detail({ campaign, account: peopleMarkers(0, accounts) }),
  [ChangeKind.SELECTED]: (campaign, accounts) =>
    t.change_selected_detail({ campaign, account: peopleMarkers(0, accounts) }),
  [ChangeKind.UNSELECTED]: (campaign, accounts) =>
    t.change_unselected_detail({ campaign, account: peopleMarkers(0, accounts) }),
  [ChangeKind.PRIORITIZED]: (campaign, accounts) =>
    t.change_prioritized_detail({ campaign, account: peopleMarkers(0, accounts) }),
};

type StreamerChangeKind =
  | ChangeKind.STREAMER_ADDED
  | ChangeKind.STREAMER_EDITED
  | ChangeKind.STREAMER_GOALS
  | ChangeKind.STREAMER_REMOVED
  | ChangeKind.STREAMER_ENABLED
  | ChangeKind.STREAMER_DISABLED;

const STREAMER_DETAILS: Record<StreamerChangeKind, DetailType> = {
  [ChangeKind.STREAMER_ADDED]: (accounts) =>
    t.change_streamer_added_detail({
      streamer: personMarker(0),
      account: peopleMarkers(1, accounts),
    }),
  [ChangeKind.STREAMER_EDITED]: (accounts) =>
    t.change_streamer_edited_detail({
      streamer: personMarker(0),
      account: peopleMarkers(1, accounts),
    }),
  [ChangeKind.STREAMER_GOALS]: (accounts) =>
    t.change_streamer_edited_detail({
      streamer: personMarker(0),
      account: peopleMarkers(1, accounts),
    }),
  [ChangeKind.STREAMER_REMOVED]: (accounts) =>
    t.change_streamer_removed_detail({
      streamer: personMarker(0),
      account: peopleMarkers(1, accounts),
    }),
  [ChangeKind.STREAMER_ENABLED]: (accounts) =>
    t.change_streamer_enabled_detail({
      streamer: personMarker(0),
      account: peopleMarkers(1, accounts),
    }),
  [ChangeKind.STREAMER_DISABLED]: (accounts) =>
    t.change_streamer_disabled_detail({
      streamer: personMarker(0),
      account: peopleMarkers(1, accounts),
    }),
};

type AccountChangeKind = ChangeKind.SETTINGS | ChangeKind.ORDER_RESET;

const ACCOUNT_DETAILS: Record<AccountChangeKind, DetailType> = {
  [ChangeKind.SETTINGS]: (accounts) =>
    t.change_settings_detail({ account: peopleMarkers(0, accounts) }),
  [ChangeKind.ORDER_RESET]: (accounts) =>
    t.change_order_reset_detail({ account: peopleMarkers(0, accounts) }),
};

export const accountChange = (kind: AccountChangeKind): ChangeToastType => ({
  kind,
  describe: ACCOUNT_DETAILS[kind],
});

// ! A campaign shows its picture inline and opens its sheet, as its rows do; one known by its id
// alone reads as a campaign that cannot be found.
export const campaignChange = (
  kind: CampaignChangeKind,
  name: string,
  campaign: CampaignType | null | undefined,
): ChangeToastType =>
  campaign
    ? {
        kind,
        describe: (accounts) => CAMPAIGN_DETAILS[kind](linkMarker(0), accounts),
        links: [
          {
            label: name || campaign.name,
            open: () => openCampaignSheet(campaign, null),
            picture: { url: campaignArtUrl(campaign), kind: PictureKind.GAME },
          },
        ],
      }
    : {
        kind,
        describe: (accounts) => CAMPAIGN_DETAILS[kind](categoryMarker(0), accounts),
        categories: [{ name: name || t.campaign_unknown(), art: undefined, url: null }],
      };

// ! One game shows with its picture, as a campaign does; several are counted.
export const gamesChange = (games: CategoryEntryType[]): ChangeToastType =>
  games.length === 1
    ? {
        kind: ChangeKind.GAME_EXCLUDED,
        describe: (accounts) =>
          t.change_game_excluded_detail({
            game: categoryMarker(0),
            account: peopleMarkers(0, accounts),
          }),
        categories: games.map(textCategory),
      }
    : {
        kind: ChangeKind.GAMES_EXCLUDED,
        describe: (accounts) =>
          t.change_games_excluded_detail({
            count: games.length,
            gameCount: strong(number(games.length)),
            account: peopleMarkers(0, accounts),
          }),
      };

export const streamerChange = (
  kind: StreamerChangeKind,
  streamer: TextPersonType,
): ChangeToastType => ({ kind, describe: STREAMER_DETAILS[kind], people: [streamer] });

export const streamerMoved = (streamer: TextPersonType, index: number): ChangeToastType => ({
  kind: ChangeKind.STREAMER_MOVED,
  describe: (accounts) =>
    t.change_streamer_moved_detail({
      streamer: personMarker(0),
      position: strong(number(index + 1)),
      account: peopleMarkers(1, accounts),
    }),
  people: [streamer],
});

type StreamersCountedKind =
  ChangeKind.STREAMERS_EDITED | ChangeKind.STREAMERS_REMOVED | ChangeKind.STREAMERS_IMPORTED;

type CountedDetailType = (args: {
  count: number;
  streamerCount: string;
  account: string;
}) => string;

const STREAMERS_COUNTED_DETAILS: Record<StreamersCountedKind, CountedDetailType> = {
  [ChangeKind.STREAMERS_EDITED]: (args) => t.change_streamers_edited_detail(args),
  [ChangeKind.STREAMERS_REMOVED]: (args) => t.change_streamers_removed_detail(args),
  [ChangeKind.STREAMERS_IMPORTED]: (args) => t.change_streamers_imported_detail(args),
};

export const streamersCounted = (kind: StreamersCountedKind, count: number): ChangeToastType => ({
  kind,
  describe: (accounts) =>
    STREAMERS_COUNTED_DETAILS[kind]({
      count,
      streamerCount: strong(number(count)),
      account: peopleMarkers(0, accounts),
    }),
});

// ! Both the Drops and the channel points settings of one account, copied onto others.
export const allSettingsCopied = (source: TextPersonType): ChangeToastType => ({
  kind: ChangeKind.COPIED_SETTINGS,
  describe: (accounts) =>
    t.change_copied_settings_detail({
      sourceAccount: personMarker(0),
      account: peopleMarkers(1, accounts),
    }),
  people: [source],
});

export const settingsImported: ChangeToastType = {
  kind: ChangeKind.SETTINGS_IMPORTED,
  describe: (accounts) =>
    t.change_settings_imported_detail({ account: peopleMarkers(0, accounts) }),
};

export const settingsCopied = (drops: boolean, source: TextPersonType): ChangeToastType => ({
  kind: drops ? ChangeKind.COPIED_DROPS : ChangeKind.COPIED_POINTS,
  describe: (accounts) =>
    drops
      ? t.change_copied_drops_detail({
          sourceAccount: personMarker(0),
          account: peopleMarkers(1, accounts),
        })
      : t.change_copied_points_detail({
          sourceAccount: personMarker(0),
          account: peopleMarkers(1, accounts),
        }),
  people: [source],
});

// ! A row of a draggable list moved: its name and its new place.
export const rowMoved = (row: string, index: number): ChangeToastType => ({
  kind: ChangeKind.FARM_ROW_MOVED,
  describe: (accounts) =>
    t.farm_change_row_moved_detail({
      row: strong(row),
      position: strong(number(index + 1)),
      account: peopleMarkers(0, accounts),
    }),
});

// ! A rule of the viewing order moved: its name and its new place in that order.
export const ruleMoved = (rule: string, index: number): ChangeToastType => ({
  kind: ChangeKind.VIEWING_RULE_MOVED,
  describe: (accounts) =>
    t.farm_viewing_rule_moved_detail({
      rule: strong(rule),
      position: strong(number(index + 1)),
      account: peopleMarkers(0, accounts),
    }),
});

// ! `SlotsMode.SINGLE_CHANNEL`'s priority list moved: its side (Drops/badges or channel points)
// and its new place among the two.
export const singlePriorityMoved = (side: string, index: number): ChangeToastType => ({
  kind: ChangeKind.SINGLE_PRIORITY_MOVED,
  describe: (accounts) =>
    t.single_priority_moved_detail({
      side: strong(side),
      position: strong(number(index + 1)),
      account: peopleMarkers(0, accounts),
    }),
});

// ! A switch saved at once, named by its setting's own label.
export const settingSwitched = (setting: string, on: boolean): ChangeToastType => ({
  kind: on ? ChangeKind.SETTING_ON : ChangeKind.SETTING_OFF,
  describe: (accounts) =>
    on
      ? t.farm_change_on_detail({ setting: strong(setting), account: peopleMarkers(0, accounts) })
      : t.farm_change_off_detail({ setting: strong(setting), account: peopleMarkers(0, accounts) }),
});

// ! A switch turned on or off at once on the accounts chosen on the Home: never offered to others.
export const chosenSettingSwitched = (setting: string, on: boolean): ChangeToastType => ({
  ...settingSwitched(setting, on),
  kind: on ? ChangeKind.CHOSEN_SETTING_ON : ChangeKind.CHOSEN_SETTING_OFF,
});

export const settingValue = (setting: string, value: string): ChangeToastType => ({
  kind: ChangeKind.SETTING_VALUE,
  describe: (accounts) =>
    t.farm_change_value_detail({
      setting: strong(setting),
      value: strong(value),
      account: peopleMarkers(0, accounts),
    }),
});

type ExclusionChangeKind =
  ChangeKind.EXCLUSION_ADDED | ChangeKind.EXCLUSION_CHANGED | ChangeKind.EXCLUSION_REMOVED;

// ! An exclusion is named as its rows show it (a category with its picture, a word between the
// language's quotes) and the sides it now covers.
export const exclusionChange = (
  kind: ExclusionChangeKind,
  subject: { name: string; categories?: TextCategoryType[] },
  sides: string,
): ChangeToastType => {
  const name = subject.categories ? categoryMarker(0) : strong(subject.name);

  return {
    kind,
    categories: subject.categories,
    describe: (accounts) => {
      const account = peopleMarkers(0, accounts);

      switch (kind) {
        case ChangeKind.EXCLUSION_ADDED:
          return t.exclusions_change_added_detail({ name, sides, account });
        case ChangeKind.EXCLUSION_CHANGED:
          return t.exclusions_change_changed_detail({ name, sides, account });
        case ChangeKind.EXCLUSION_REMOVED:
          return t.exclusions_change_removed_detail({ name, account });
      }
    },
  };
};

export const bulk = $state<BulkStateType>({ open: false, sourceIds: [], changes: [] });

export const closeBulk = (): void => {
  bulk.open = false;
  bulk.sourceIds = [];
  bulk.changes = [];
};

export const changedWhenSaved = async (
  saved: Promise<boolean>,
  sourceId: string,
  said: ChangeToastType,
  change: AccountChangeType,
): Promise<boolean> => {
  if (!(await saved)) {
    return false;
  }

  changed([sourceId], said, change);

  return true;
};

export const changeAccounts = async (
  accountIds: string[],
  said: ChangeToastType,
  change: (settings: AccountSettingsType) => void,
): Promise<void> => {
  const saved = await Promise.all(accountIds.map((id) => updateAccountSettings(id, change)));
  const sources = accountIds.filter((_, index) => saved[index]);

  if (sources.length > 0) {
    changed(sources, said, change);
  }
};

// ! Ignoring one Drop is a choice of what to farm, as ignoring its campaign: told and offered alike.
export const setDropIgnored = (
  accountIds: string[],
  campaign: CampaignType,
  dropId: string,
  ignored: boolean,
): Promise<void> =>
  changeAccounts(
    accountIds,
    campaignChange(
      ignored ? ChangeKind.IGNORED : ChangeKind.UNIGNORED,
      campaign.drops.find((drop) => drop.id === dropId)?.name ?? dropId,
      campaign,
    ),
    (settings) => setDropIgnoredIn(settings, dropId, ignored),
  );

const accountPeople = (sourceIds: string[]): TextPersonType[] =>
  (app.snapshot?.accounts ?? []).filter((a) => sourceIds.includes(a.id)).map(accountPerson);

// ! Told with no offer to apply it elsewhere: every account it changed is named, each with its picture.
export const announceChange = (sourceIds: string[], said: ChangeToastType): void => {
  const named = accountPeople(sourceIds);

  toast(ToastKind.SUCCESS, CHANGE_TITLES[said.kind](), {
    description: said.describe(named.length),
    links: said.links,
    people: [...(said.people ?? []), ...named],
    categories: said.categories,
  });
};

// ! Offered by its kind alone (`CHANGES_TO_OTHERS`), never by whether another account would change:
// turning a switch on and off offers the same, the dialog then greys the accounts already set.
export const changed = (
  sourceIds: string[],
  said: ChangeToastType,
  change: AccountChangeType,
): void => {
  const people = said.people ?? [];
  const named = accountPeople(sourceIds);
  const others = (app.snapshot?.accounts ?? []).filter((a) => !sourceIds.includes(a.id));

  if (others.length === 0 || !offeredToOthers(CHANGES_TO_OTHERS[said.kind])) {
    announceChange(sourceIds, said);

    return;
  }

  if (!sameValue(bulk.sourceIds, sourceIds)) {
    bulk.sourceIds = sourceIds;
    bulk.changes = [];
  }

  bulk.changes.push(change);

  const count = bulk.changes.length;
  const single = count === 1;

  toast(ToastKind.SUCCESS, CHANGE_TITLES[single ? said.kind : ChangeKind.SETTINGS](), {
    key: BULK_TOAST_KEY,
    description: single
      ? said.describe(named.length)
      : t.bulk_changes({
          count,
          formattedCount: strong(number(count)),
          account: peopleMarkers(0, named.length),
        }),
    links: single ? said.links : undefined,
    people: single ? [...people, ...named] : named,
    categories: single ? said.categories : undefined,
    action: { label: t.bulk_apply_others(), icon: IconName.USERS, run: () => (bulk.open = true) },
    onend: () => {
      if (!bulk.open) {
        closeBulk();
      }
    },
  });
};

export const applyToAccounts = async (accountIds: string[]): Promise<void> => {
  const changes = [...bulk.changes];
  const results = await Promise.all(
    accountIds.map((id) => {
      const target = app.snapshot?.accounts.find((a) => a.id === id);

      if (!target || !wouldChange(target, changes)) {
        return Promise.resolve(false);
      }

      // ! One by one, as they were made: a change may have to go before the next (`steps`).
      return changes.reduce<Promise<boolean>>(
        (_, change) => updateAccountSettings(id, (settings) => change(settings, target)),
        Promise.resolve(false),
      );
    }),
  );

  const applied = results.filter(Boolean).length;

  if (applied > 0) {
    toast(ToastKind.SUCCESS, t.bulk_applied_title(), {
      description: t.bulk_applied_accounts({
        count: applied,
        formattedCount: strong(number(applied)),
      }),
    });
  }
};
