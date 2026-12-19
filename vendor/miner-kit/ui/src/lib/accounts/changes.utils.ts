// ! Lists differ between accounts: a place is kept as the item's neighbours, not a bare rank.

import type { AccountSettingsType } from "../bindings/AccountSettingsType";
import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import { IgnoredKind } from "../bindings/IgnoredKind";
import { CAMPAIGN_PAGE_SIDES, IGNORED_OWN_SIDE } from "../../platform/exclusions";
import { addIgnored, removeIgnored, sidesWith } from "./exclusions.utils";

export type PlaceType = { previous: string | null; next: string | null; index: number };

export type DeltaType = { added: string[]; removed: string[] };

export const placeOf = (list: string[], key: string): PlaceType => {
  const index = list.indexOf(key);

  return {
    previous: index > 0 ? list[index - 1] : null,
    next: index >= 0 && index < list.length - 1 ? list[index + 1] : null,
    index: Math.max(index, 0),
  };
};

const placeLike = (list: string[], key: string, place: PlaceType): string[] => {
  const rest = list.filter((item) => item !== key);
  let at = Math.min(place.index, rest.length);

  if (place.previous !== null && rest.includes(place.previous)) {
    at = rest.indexOf(place.previous) + 1;
  } else if (place.next !== null && rest.includes(place.next)) {
    at = rest.indexOf(place.next);
  }

  rest.splice(at, 0, key);

  return rest;
};

export const moveLike = (list: string[], key: string, place: PlaceType): string[] | null =>
  list.includes(key) ? placeLike(list, key, place) : null;

export const reorderBy = <T>(items: T[], keyOf: (item: T) => string, order: string[]): T[] => {
  const byKey = new Map(items.map((item) => [keyOf(item), item]));

  return order.flatMap((key) => byKey.get(key) ?? []);
};

export const setCampaignIgnoredIn = (
  settings: AccountSettingsType,
  campaignId: string,
  ignored: boolean,
): void => {
  if (!ignored) {
    removeIgnored(settings.exclusions, IgnoredKind.CAMPAIGN, campaignId);

    return;
  }

  addIgnored(settings.exclusions, {
    kind: IgnoredKind.CAMPAIGN,
    id: campaignId,
    sides: sidesWith(CAMPAIGN_PAGE_SIDES),
  });
  settings.farm.campaign_order = settings.farm.campaign_order.filter((id) => id !== campaignId);
};

// ! Ignored from a page, a reward is stopped on its own side only: the rest of its campaign stays.
export const setDropIgnoredIn = (
  settings: AccountSettingsType,
  dropId: string,
  ignored: boolean,
  campaignId?: string,
  kind: IgnoredKind = IgnoredKind.DROP,
): void => {
  const own = IGNORED_OWN_SIDE[kind];

  if (!ignored || own === undefined) {
    settings.exclusions.ignored = settings.exclusions.ignored.filter(
      (entry) => entry.kind === IgnoredKind.CAMPAIGN || entry.id !== dropId,
    );

    return;
  }

  addIgnored(settings.exclusions, {
    kind,
    id: dropId,
    campaign_id: campaignId,
    sides: sidesWith([own]),
  });
};

export const miningOrder = (
  settings: AccountSettingsType,
  target: AccountSnapshotType,
): string[] => {
  const placed = settings.farm.campaign_order;

  return [
    ...placed,
    ...target.queue.map((item) => item.campaign_id).filter((id) => !placed.includes(id)),
  ];
};

// ! Only the order down to the last campaign placed by hand stays pinned: new campaigns still find their place after it.
export const pinnedPrefix = (order: string[], placed: Iterable<string>): string[] => {
  const keep = new Set(placed);
  const last = order.reduce((at, id, index) => (keep.has(id) ? index : at), -1);

  return order.slice(0, last + 1);
};

export const setCampaignPinnedIn = (
  settings: AccountSettingsType,
  campaignId: string,
  pinned: boolean,
): void => {
  const others = settings.farm.pinned_campaign_ids.filter((id) => id !== campaignId);

  settings.farm.pinned_campaign_ids = pinned ? [...others, campaignId] : others;
};

// ! Also pinned: with a row's « only my pinned » on, a campaign farmed first must not be left out.
export const prioritizeIn = (settings: AccountSettingsType, campaignId: string): void => {
  const farm = settings.farm;

  farm.campaign_order = [campaignId, ...farm.campaign_order.filter((id) => id !== campaignId)];

  if (!farm.pinned_campaign_ids.includes(campaignId)) {
    farm.pinned_campaign_ids = [...farm.pinned_campaign_ids, campaignId];
  }
};
