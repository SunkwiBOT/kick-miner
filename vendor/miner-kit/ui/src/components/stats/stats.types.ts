import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
import type { StreamerPointsType } from "../../lib/bindings/StreamerPointsType";
import type { HistoryStatsResponseType } from "../../lib/bindings/HistoryStatsResponseType";
import type { IconName } from "../../lib/icons.constants";

export type StatsPeriodDaysType = 7 | 30 | 90;

// ! The channels of one day's reason: the server's top few, and how many there were in all.
export type StatsSegmentChannelsType = { top: StreamerPointsType[]; count: number };

export type StatsDayBucketType = {
  ms: number;
  dateLabel: string;
  byReason: Record<string, number>;
  channels: Record<string, StatsSegmentChannelsType>;
  total: number;
};

// ! How a platform marks one event on a streamer's points curve: `text` colours its icon,
// `bg` fills its dot.
export type StatsCurveMarkerType = { icon: IconName; text: string; bg: string };

export type StatsCurveLegendEntryType = { marker: StatsCurveMarkerType; label: () => string };

// ! The span of time the curve shows, in milliseconds: the whole period, or a zoom into it.
export type StatsCurveViewType = { start: number; end: number };

export type StatsReasonToneType = { bg: string; fill: string };

export type StatsBarRowType = {
  key: string;
  label: string;
  url: string | null;
  art: string | undefined;
  value: number;
};

// ! A platform's own total, with its top streamer, after the shared tiles.
export type StatsTileViewType = {
  key: string;
  icon: IconName;
  label: () => string;
  total: (stats: HistoryStatsResponseType | null) => number;
  top: (stats: HistoryStatsResponseType | null) => string | undefined;
};

export type StatsActionPropsType = {
  accounts: AccountSnapshotType[];
  accountIds: string[] | undefined;
  period: StatsPeriodDaysType;
  // ! A notice of `PLATFORM_STATS_NOTICE` drawn again in the page header: its « ? » once closed.
  help?: boolean;
};
