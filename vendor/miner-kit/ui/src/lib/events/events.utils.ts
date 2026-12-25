import { EventKind } from "../bindings/EventKind";
import type { MinerEventType } from "../bindings/MinerEventType";
import { Notice } from "../bindings/Notice";
import { IconName } from "../icons.constants";
import { platformEventIcon } from "../../platform/events";
import {
  EVENT_ICONS,
  MINING_TYPE_ALL,
  KIND_GROUPS,
  POINTS_ROUTINE,
  type MiningTypeFilterType,
} from "./events.constants";

const NOTICE_ICONS: Partial<Record<Notice, IconName>> = {
  [Notice.SESSION_VALID_AGAIN]: IconName.LOG_IN,
  [Notice.GOAL_RESUMED]: IconName.TARGET,
};

// ! An information line's own kind says nothing: what it is about does (channel points paused, a
// campaign that waits).
const infoIcon = ({ context }: MinerEventType): IconName | undefined => {
  if (context.points_pause) {
    return IconName.CHANNEL_POINTS;
  }

  return context.queue_block ? IconName.CLOCK : context.notice && NOTICE_ICONS[context.notice];
};

// ! What happened, never what it happened to: a campaign's or a reward's picture stands in the
// sentence, beside its name.
export const eventIcon = (event: MinerEventType): IconName =>
  (event.kind === EventKind.INFO ? infoIcon(event) : undefined) ??
  platformEventIcon(event) ??
  EVENT_ICONS[event.kind];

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
