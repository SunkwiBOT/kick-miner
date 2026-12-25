import type { AccountSettingsType } from "../bindings/AccountSettingsType";
import type { FarmRowKind } from "../bindings/FarmRowKind";
import { MinerKind } from "../bindings/MinerKind";
import { t } from "../i18n/i18n.svelte";
import { showSpotlight, spotlightAround } from "../spotlight.svelte";
import { navigateTab } from "../state/router";
import {
  ACCOUNT_DROPS_TAB_PARAM,
  ACCOUNT_POINTS_TAB_PARAM,
  AccountDropsTab,
  AccountPointsTab,
} from "../state/routes.constants";
import { Page } from "../state/state.constants";
import { PLATFORM_FARM_MASTERS } from "../../platform/farm";
import type { TextLinkType } from "../text.utils";
import type { FarmMasterKey } from "./farm.utils";

// ! What an account farms comes from its master switches alone: each campaign side's
// (`farm.masters`, at the top of the Drops page's « Order » tab) and channel points'
// (`channel_points.enabled`, at the top of the Channel points page).
export const farmsCampaigns = (settings: AccountSettingsType): boolean =>
  Object.values(settings.farm.masters).some(Boolean);

export const farmsPoints = (settings: AccountSettingsType): boolean =>
  settings.channel_points.enabled;

export const farmsNothing = (settings: AccountSettingsType): boolean =>
  !farmsCampaigns(settings) && !farmsPoints(settings);

export type FarmSwitchType = {
  key: string;
  miner: MinerKind;
  label: () => string;
  hint: () => string;
  // ! What its hint names (`linkMarker`), for this account.
  links?: (accountId: string) => TextLinkType[];
  on: (settings: AccountSettingsType) => boolean;
  set: (settings: AccountSettingsType, on: boolean) => void;
};

export const POINTS_SWITCH: FarmSwitchType = {
  key: "channel_points",
  miner: MinerKind.POINTS,
  label: () => t.farm_master_points(),
  hint: () => t.farm_master_points_hint(),
  on: farmsPoints,
  set: (settings, on) => {
    settings.channel_points.enabled = on;
  },
};

// ! Functions, not module-scope constants: `platform/farm` and this module may load in either
// order (see `slotsModes`).
export const campaignSwitches = (): FarmSwitchType[] =>
  PLATFORM_FARM_MASTERS.map((master) => ({
    key: master.key,
    miner: master.miner,
    label: master.label,
    hint: master.hint,
    links: master.links,
    on: (settings) => settings.farm.masters[master.key],
    set: (settings, on) => {
      settings.farm.masters[master.key] = on;
    },
  }));

export const farmSwitches = (): FarmSwitchType[] => [...campaignSwitches(), POINTS_SWITCH];

export const FARM_MASTERS_SELECTOR = "[data-farm-masters]";
export const POINTS_MASTER_SELECTOR = "[data-points-master]";

export const openCampaignMasters = (accountId: string): void => {
  navigateTab(Page.ACCOUNT_DROPS, ACCOUNT_DROPS_TAB_PARAM, AccountDropsTab.RULES, accountId);
  void showSpotlight([FARM_MASTERS_SELECTOR]);
};

export const openCampaignMaster = (accountId: string, key: FarmMasterKey): void => {
  navigateTab(Page.ACCOUNT_DROPS, ACCOUNT_DROPS_TAB_PARAM, AccountDropsTab.RULES, accountId);
  void showSpotlight([`[data-farm-master="${key}"]`]);
};

export const openFarmRow = (accountId: string, kind: FarmRowKind): void => {
  navigateTab(Page.ACCOUNT_DROPS, ACCOUNT_DROPS_TAB_PARAM, AccountDropsTab.RULES, accountId);
  void showSpotlight([`[data-farm-row="${kind}"]`]);
};

export const openFarmRows = (accountId: string): void => {
  navigateTab(Page.ACCOUNT_DROPS, ACCOUNT_DROPS_TAB_PARAM, AccountDropsTab.RULES, accountId);
  void showSpotlight([
    spotlightAround(() => document.querySelector("[data-farm-row]"), "[data-slot='card']"),
  ]);
};

export const openPointsMaster = (accountId: string): void => {
  navigateTab(Page.ACCOUNT_POINTS, ACCOUNT_POINTS_TAB_PARAM, AccountPointsTab.STREAMERS, accountId);
  void showSpotlight([POINTS_MASTER_SELECTOR]);
};

export const openChannelList = (accountId: string): void => {
  navigateTab(Page.ACCOUNT_POINTS, ACCOUNT_POINTS_TAB_PARAM, AccountPointsTab.STREAMERS, accountId);
  void showSpotlight(["[data-channel-list]"]);
};

// ! Every master switch by its name, in the order the platform's sentences name them (`farmOff`,
// `farmNothing`).
export const masterLinks = (accountId: string): TextLinkType[] => [
  ...PLATFORM_FARM_MASTERS.map(({ key, label }) => ({
    label: label(),
    open: () => openCampaignMaster(accountId, key),
  })),
  { label: POINTS_SWITCH.label(), open: () => openPointsMaster(accountId) },
];
