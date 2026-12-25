import { BetResult } from "../bindings/BetResult";
import { EventKind } from "../bindings/EventKind";
import type { PredictionExportQueryType } from "../bindings/PredictionExportQueryType";
import type { HistoryPredictionsQueryType } from "../bindings/HistoryPredictionsQueryType";
import type { HistoryPredictionsResponseType } from "../bindings/HistoryPredictionsResponseType";
import type { JournalPredictionType } from "../bindings/JournalPredictionType";
import { PredictionSkip } from "../bindings/PredictionSkip";
import { Strategy } from "../bindings/Strategy";
import { MINUTE_MS } from "../time/time.constants";
import { inRange } from "./demo-time";
import { demo, iso } from "./demo-state";

// ! The demo's predictions are the journal's results of the accounts recording them, each given
// two sides with made-up numbers, shaped like the core's export records.
const recordingAccounts = () =>
  demo.accounts.filter((account) => account.settings.channel_points.prediction_history);

const UNBET: {
  title: string;
  minutesAgo: number;
  skip?: PredictionSkip;
  canceled?: boolean;
  sides: [string, number][];
}[] = [
  {
    title: "Will we win this round?",
    minutesAgo: 38,
    skip: PredictionSkip.PREDICTIONS_OFF,
    sides: [
      ["Yes", 42_300],
      ["No", 14_100],
    ],
  },
  {
    title: "How many deaths before the boss?",
    minutesAgo: 95,
    skip: PredictionSkip.CLOSED_BEFORE_BET_TIME,
    sides: [
      ["0 to 3", 8_200],
      ["4 to 9", 21_750],
      ["10 or more", 11_050],
    ],
  },
  {
    title: "First try?",
    minutesAgo: 160,
    canceled: true,
    sides: [
      ["Yes", 5_400],
      ["No", 1_350],
    ],
  },
];

const PREDICTIONS_START = Date.now();

export const demoHistoryPredictions = (
  query: HistoryPredictionsQueryType,
): HistoryPredictionsResponseType => {
  const beforeMs = query.before_at ? Date.parse(query.before_at) : Infinity;
  const predictions = recordingAccounts()
    .filter((account) => !query.account_ids || query.account_ids.includes(account.id))
    .flatMap((account) =>
      UNBET.flatMap((unbet, index): JournalPredictionType[] => {
        const channels = account.settings.channel_points.streamers;
        const channel = channels.at(index % Math.max(1, channels.length));

        return channel
          ? [
              {
                id: `demo-${account.id}-${index}`,
                row: index,
                account_id: account.id,
                account_login: account.login,
                channel: channel.login,
                title: unbet.title,
                created_at: iso(PREDICTIONS_START - (unbet.minutesAgo + 10) * MINUTE_MS),
                ended_at: iso(PREDICTIONS_START - unbet.minutesAgo * MINUTE_MS),
                canceled: unbet.canceled ?? false,
                skip: unbet.skip,
                outcomes: unbet.sides.map(([title, points], side) => ({
                  title,
                  points,
                  users: Math.round(points / 180),
                  winner: !unbet.canceled && side === 1,
                })),
              },
            ]
          : [];
      }),
    )
    .filter((prediction) => Date.parse(prediction.ended_at) < beforeMs)
    .sort((a, b) => Date.parse(b.ended_at) - Date.parse(a.ended_at));

  return { predictions };
};

export const demoPredictions = (query: PredictionExportQueryType) => {
  const sinceMs = query.since ? Date.parse(query.since) : -Infinity;
  const untilMs = query.until ? Date.parse(query.until) : Infinity;
  const recording = new Set(recordingAccounts().map((account) => account.id));

  return demo.journal
    .filter(
      (event) =>
        event.kind === EventKind.PREDICTION_RESULT &&
        recording.has(event.account_id) &&
        inRange(event, sinceMs, untilMs) &&
        (!query.account_ids || query.account_ids.includes(event.account_id)) &&
        (!query.channels || query.channels.includes(event.context.channel ?? "")),
    )
    .map((event) => {
      const won = event.context.bet_result === BetResult.WIN;
      const createdMs = Date.parse(event.at) - 180_000;
      const poolPoints = 15_000;
      const snapshot = (points: number, users: number, scale: number) => ({
        points: points * scale,
        users: users * scale,
        odds: Number((poolPoints / points).toFixed(2)),
      });
      const side = (id: string, title: string, points: number, users: number) => ({
        id,
        title,
        at_bet: snapshot(points, users, 1),
        at_close: snapshot(points, users, 2),
      });

      return {
        id: `demo-${event.id}`,
        account_id: event.account_id,
        account: event.account_login,
        channel: event.context.channel ?? "",
        title: "Will we win this round?",
        created_at: iso(createdMs),
        window_seconds: 120,
        locked_at: iso(createdMs + 120_000),
        ended_at: event.at,
        status: "RESOLVED",
        winning_outcome_id: won ? "yes" : "no",
        bet_at: iso(createdMs + 110_000),
        strategy: Strategy.SMART,
        picked_outcome_id: "yes",
        pick_reason: null,
        stake: event.context.staked ?? null,
        result: event.context.bet_result ?? null,
        payout: event.context.points_won ?? 0,
        skip_reason: null,
        outcomes: [side("yes", "Yes", 6_000, 40), side("no", "No", 9_000, 25)],
      };
    });
};

const csvCell = (value: string | number | null): string => {
  const text = value === null ? "" : String(value);

  return /[",\r\n]/.test(text) ? `"${text.replaceAll('"', '""')}"` : text;
};

// ! The same columns, in the same order, as the real export (`src/predictions/history.rs`).
const PREDICTIONS_CSV_HEADER = [
  "Prediction ID",
  "Account",
  "Channel",
  "Title",
  "Created",
  "Locked",
  "Ended",
  "Status",
  "Outcome ID",
  "Outcome",
  "Winner",
  "Bet-time points",
  "Bet-time users",
  "Bet-time odds",
  "Closing points",
  "Closing users",
  "Closing odds",
  "Bet time",
  "Strategy",
  "Picked",
  "Pick reason",
  "Stake",
  "Result",
  "Payout",
  "Skip reason",
];

export const demoPredictionsCsv = (records: ReturnType<typeof demoPredictions>): string => {
  const rows = records.flatMap((record) =>
    record.outcomes.map((outcome) => [
      record.id,
      record.account,
      record.channel,
      record.title,
      record.created_at,
      record.locked_at,
      record.ended_at,
      record.status,
      outcome.id,
      outcome.title,
      String(record.winning_outcome_id === outcome.id),
      outcome.at_bet.points,
      outcome.at_bet.users,
      outcome.at_bet.odds,
      outcome.at_close.points,
      outcome.at_close.users,
      outcome.at_close.odds,
      record.bet_at,
      record.strategy,
      String(record.picked_outcome_id === outcome.id),
      record.pick_reason,
      record.stake,
      record.result,
      record.payout,
      record.skip_reason,
    ]),
  );

  return `\uFEFF${[PREDICTIONS_CSV_HEADER, ...rows]
    .map((cells) => cells.map(csvCell).join(","))
    .join("\r\n")}\r\n`;
};
