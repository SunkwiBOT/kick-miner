import type { AccountSnapshotType } from "../bindings/AccountSnapshotType";
import type { JournalPredictionOutcomeType } from "../bindings/JournalPredictionOutcomeType";
import type { JournalPredictionType } from "../bindings/JournalPredictionType";
import type { MinerEventType } from "../bindings/MinerEventType";
import { historyView, type HistoryViewType } from "../events/detail.utils";
import { EVENT_KIND_LABELS } from "../events/labels.utils";
import { formatPercent, percent, points } from "../format.utils";
import { t } from "../i18n/i18n.svelte";
import { plainSentence, strong, type SentenceType } from "../text.utils";

// ! What each side gathered, the winner told first, then why no bet went.
const predictionDetail = (
  prediction: JournalPredictionType,
  login: string | undefined,
  noBet: SentenceType,
): SentenceType[] => {
  const total = prediction.outcomes.reduce((sum, outcome) => sum + outcome.points, 0);
  const side = (outcome: JournalPredictionOutcomeType): string =>
    t.journal_prediction_side({
      side: strong(outcome.title),
      share: strong(formatPercent(percent(outcome.points, total))),
      points: t.ev_points_amount({
        count: outcome.points,
        points: points(outcome.points, login),
      }),
    });
  const winners = prediction.outcomes.filter((outcome) => outcome.winner);
  const others = prediction.outcomes.filter((outcome) => !outcome.winner);

  return [
    ...[
      ...(prediction.canceled ? [t.journal_prediction_canceled()] : []),
      ...winners.map((outcome) => t.journal_prediction_winner({ side: side(outcome) })),
      ...others.map(side),
    ].map(plainSentence),
    noBet,
  ];
};

export const journalView = (
  event: MinerEventType,
  prediction: JournalPredictionType | undefined,
  accounts: AccountSnapshotType[],
): HistoryViewType => {
  const view = historyView(event, accounts);

  return prediction
    ? {
        ...view,
        sentence: {
          ...view.sentence,
          text: t.journal_prediction({ title: strong(prediction.title) }),
        },
        detail: predictionDetail(
          prediction,
          event.context.channel,
          view.sentence.text ? view.sentence : plainSentence(EVENT_KIND_LABELS[event.kind]()),
        ),
      }
    : view;
};
