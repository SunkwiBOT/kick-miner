import { ClockFormat } from "../bindings/ClockFormat";
import { DateFormat } from "../bindings/DateFormat";
import { locale, t } from "../i18n/i18n.svelte";
import { keepFormats } from "../intl.utils";
import { span } from "./span.utils";
import { type LiveTextType, strong } from "../text.utils";
import { MINUTE_MS, SECOND_MS } from "./time.constants";
import { timePreferences } from "./time.svelte";

export const dateFormat = keepFormats(
  (locale, options: Intl.DateTimeFormatOptions) => new Intl.DateTimeFormat(locale, options),
);

type PartsType = { year: string; month: string; day: string };

const toMs = (value: string | number): number =>
  typeof value === "number" ? value : new Date(value).getTime();

export const hour12 = (format: ClockFormat): boolean | undefined => {
  switch (format) {
    case ClockFormat.H12:
      return true;
    case ClockFormat.H24:
      return false;
    case ClockFormat.AUTO:
      return undefined;
  }
};

const clockOptions = (format: ClockFormat): Intl.DateTimeFormatOptions => ({
  timeZone: timePreferences.zone,
  hour: "2-digit",
  minute: "2-digit",
  hour12: hour12(format),
});

const dateParts = (
  ms: number,
  year: NonNullable<Intl.DateTimeFormatOptions["year"]>,
): PartsType => {
  const parts = dateFormat("en-US", {
    timeZone: timePreferences.zone,
    year,
    month: "2-digit",
    day: "2-digit",
  }).formatToParts(ms);
  const part = (type: Intl.DateTimeFormatPartTypes): string =>
    parts.find((item) => item.type === type)?.value ?? "";

  return { year: part("year"), month: part("month"), day: part("day") };
};

export const formatDateAs = (
  value: string | number,
  short: boolean,
  format: DateFormat,
): string => {
  const ms = toMs(value);
  const { year, month, day } = dateParts(ms, short ? "2-digit" : "numeric");

  switch (format) {
    case DateFormat.DAY_MONTH_YEAR:
      return `${day}/${month}/${year}`;
    case DateFormat.MONTH_DAY_YEAR:
      return `${month}/${day}/${year}`;
    case DateFormat.YEAR_MONTH_DAY:
      return `${year}-${month}-${day}`;
    case DateFormat.AUTO:
      return dateFormat(locale.current, {
        timeZone: timePreferences.zone,
        year: short ? "2-digit" : "numeric",
        month: "2-digit",
        day: "2-digit",
      }).format(ms);
  }
};

export const formatDate = (value: string | number, short: boolean): string =>
  formatDateAs(value, short, timePreferences.dateFormat);

export const formatClockAs = (value: string | number, format: ClockFormat): string =>
  dateFormat(locale.current, clockOptions(format)).format(toMs(value));

export const formatClock = (value: string | number): string =>
  formatClockAs(value, timePreferences.clockFormat);

export const formatClockWithSeconds = (value: string | number): string =>
  dateFormat(locale.current, {
    ...clockOptions(timePreferences.clockFormat),
    second: "2-digit",
  }).format(toMs(value));

export const formatShortDateTime = (value: string | number): string =>
  `${formatDate(value, true)} ${formatClock(value)}`;

export const formatShortDateTimeWithSeconds = (value: string | number): string =>
  `${formatDate(value, true)} ${formatClockWithSeconds(value)}`;

export const formatWeekdayDay = (ms: number): string =>
  dateFormat(locale.current, {
    timeZone: timePreferences.zone,
    weekday: "short",
    day: "numeric",
  }).format(ms);

export const formatDayMonth = (ms: number): string =>
  dateFormat(locale.current, {
    timeZone: timePreferences.zone,
    day: "numeric",
    month: "short",
  }).format(ms);

export const formatWeekdayDayMonth = (ms: number): string =>
  dateFormat(locale.current, {
    timeZone: timePreferences.zone,
    weekday: "short",
    day: "numeric",
    month: "short",
  }).format(ms);

export const zoneOffsetMs = (ms: number, zone: string): number => {
  const format = dateFormat("en-US", {
    timeZone: zone,
    year: "numeric",
    month: "numeric",
    day: "numeric",
    hour: "numeric",
    minute: "numeric",
    hourCycle: "h23",
  });

  const parts = format.formatToParts(ms);
  const value = (type: Intl.DateTimeFormatPartTypes): number =>
    Number(parts.find((item) => item.type === type)?.value ?? 0);
  const wallClock = Date.UTC(
    value("year"),
    value("month") - 1,
    value("day"),
    value("hour"),
    value("minute"),
  );

  return wallClock - Math.floor(ms / MINUTE_MS) * MINUTE_MS;
};

// ! A ms value whose UTC getters read like the zone's wall clock at the real time `ms`;
// the inverse resolves a wall-clock value back to the real ms it falls on in that zone,
// refined once because the zone's offset at the wall value can differ at a DST edge.
export const zoneWallMs = (ms: number, zone: string): number => ms + zoneOffsetMs(ms, zone);

export const wallMsToZoneMs = (wallMs: number, zone: string): number => {
  const approx = wallMs - zoneOffsetMs(wallMs, zone);

  return wallMs - zoneOffsetMs(approx, zone);
};

export const formatZoneOffset = (zone: string, now: number): string => {
  const minutes = Math.round(zoneOffsetMs(now, zone) / MINUTE_MS);

  if (minutes === 0) {
    return "UTC";
  }

  const sign = minutes > 0 ? "+" : "−";
  const hours = Math.floor(Math.abs(minutes) / 60);
  const rest = Math.abs(minutes) % 60;

  return `UTC${sign}${hours}${rest ? `:${String(rest).padStart(2, "0")}` : ""}`;
};

const reportParts = (
  ms: number,
  zone: string,
): Partial<Record<Intl.DateTimeFormatPartTypes, string>> => {
  const format = dateFormat("en-US", {
    timeZone: zone,
    year: "numeric",
    month: "2-digit",
    day: "2-digit",
    hour: "2-digit",
    minute: "2-digit",
    second: "2-digit",
    hourCycle: "h23",
  });

  return Object.fromEntries(format.formatToParts(ms).map((item) => [item.type, item.value]));
};

// ! The core's report layout (`%Y-%m-%d %H:%M:%S %:z`) in the zone the app shows, whatever the language.
export const formatReportTime = (value: string | number, zone: string): string => {
  const ms = toMs(value);
  const { year, month, day, hour, minute, second } = reportParts(ms, zone);
  const minutes = Math.round(zoneOffsetMs(ms, zone) / MINUTE_MS);
  const sign = minutes < 0 ? "-" : "+";
  const hours = String(Math.floor(Math.abs(minutes) / 60)).padStart(2, "0");
  const rest = String(Math.abs(minutes) % 60).padStart(2, "0");

  return `${year}-${month}-${day} ${hour}:${minute}:${second} ${sign}${hours}:${rest}`;
};

// ! The core's `%H:%M` of a report, for the end of a group of requests.
export const formatReportClock = (value: string | number, zone: string): string => {
  const { hour, minute } = reportParts(toMs(value), zone);

  return `${hour}:${minute}`;
};

export const listTimeZones = (): string[] => Intl.supportedValuesOf("timeZone");

export const relativeTime = (iso: string | undefined, now: number): string => {
  if (!iso) {
    return "";
  }

  const diff = new Date(iso).getTime() - now;
  const seconds = Math.round(Math.abs(diff) / SECOND_MS);
  const { minutes, hours, days } = span(diff);

  if (diff < 0 || seconds === 0) {
    if (seconds < 60) {
      return t.time_seconds_ago({ secondsCount: seconds });
    }

    if (minutes < 60) {
      return t.time_minutes_ago({ minutesCount: minutes });
    }

    return hours < 48
      ? t.time_hours_ago({ hoursCount: hours })
      : t.time_days_ago({ daysCount: days });
  }

  if (seconds < 60) {
    return t.time_in_seconds({ secondsCount: seconds });
  }

  if (minutes < 60) {
    return t.time_in_minutes({ minutesCount: minutes });
  }

  return hours < 48 ? t.time_in_hours({ hoursCount: hours }) : t.time_in_days({ daysCount: days });
};

const WIDEST_AGO_COUNT = 59;

export const liveAgo = (
  iso: string,
  now: number,
  sentence: (time: string) => string,
): LiveTextType => ({
  text: sentence(strong(relativeTime(iso, now))),
  widest: [
    t.time_seconds_ago({ secondsCount: WIDEST_AGO_COUNT }),
    t.time_minutes_ago({ minutesCount: WIDEST_AGO_COUNT }),
  ].map((time) => sentence(strong(time))),
});
