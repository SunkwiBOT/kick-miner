import type { MinerEventType } from "../bindings/MinerEventType";
import type { IconName } from "../icons.constants";
import { platformEventIcon } from "../../platform/events";
import {
  EVENT_ICONS,
  MINING_TYPE_ALL,
  KIND_GROUPS,
  POINTS_ROUTINE,
  type MiningTypeFilterType,
} from "./events.constants";

export const eventIcon = (event: MinerEventType): IconName =>
  platformEventIcon(event) ?? EVENT_ICONS[event.kind];

export const kindGroupsOf = (miningType: MiningTypeFilterType) =>
  KIND_GROUPS.filter(
    (entry) => miningType === MINING_TYPE_ALL || entry.categories.includes(miningType),
  );

export const recentEvents = (
  live: MinerEventType[],
  recent: MinerEventType[],
  keep: (event: MinerEventType) => boolean,
  max: number,
): MinerEventType[] =>
  [...live, ...recent]
    .filter((e) => keep(e) && !POINTS_ROUTINE.has(e.kind))
    .filter((e, i, all) => all.findIndex((o) => o.at === e.at && o.title === e.title) === i)
    .sort((a, b) => Date.parse(b.at) - Date.parse(a.at) || b.id - a.id)
    .slice(0, max);
