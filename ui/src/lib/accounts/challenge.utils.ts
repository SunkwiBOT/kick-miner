import type { ChallengeViewType } from "../bindings/ChallengeViewType";
import { t } from "../i18n/i18n.svelte";
import { strong } from "../text.utils";

export const challengeProgressLabel = ({
  in_minutes: inMinutes,
  progress,
  threshold,
}: ChallengeViewType): string =>
  inMinutes
    ? t.challenge_progress_minutes({ current: strong(progress), required: strong(threshold) })
    : t.challenge_progress_count({ current: strong(progress), required: strong(threshold) });
