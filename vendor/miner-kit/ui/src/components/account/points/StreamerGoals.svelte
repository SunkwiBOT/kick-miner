<script lang="ts">
  import type { MilestoneType } from "../../../lib/bindings/MilestoneType";
  import type { StreamerSettingsType } from "../../../lib/bindings/StreamerSettingsType";
  import type { StreamerViewType } from "../../../lib/bindings/StreamerViewType";
  import { number } from "../../../lib/format.utils";
  import { formatDate } from "../../../lib/time/time.utils";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { IconName } from "../../../lib/icons.constants";
  import {
    milestoneCurrent,
    milestoneKey,
    milestoneTitle,
    milestoneValue,
    reachedOf,
  } from "../../../lib/points/milestones.utils";
  import { strong } from "../../../lib/text.utils";
  import { BadgeMeaning } from "../../../lib/badge-meanings.constants";
  import Badge from "../../ui/Badge.svelte";
  import IconButton from "../../ui/IconButton.svelte";
  import ProgressLine from "../../ui/ProgressLine.svelte";
  import { ButtonSize, ButtonVariant } from "../../ui/button.constants";
  import {
    EMPTY_VALUE,
    ProgressFill,
    ProgressLayout,
    ProgressLook,
    dropLook,
  } from "../../ui/ui.constants";

  type StreamerGoalsPropsType = {
    streamer: StreamerSettingsType;
    view: StreamerViewType | undefined;
    onedit: (milestone: MilestoneType) => void;
    onremove: (milestone: MilestoneType) => void;
  };

  let { streamer, view, onedit, onremove }: StreamerGoalsPropsType = $props();
</script>

<!-- ! Each goal of the channel on its own row: its badge, what it stands at, and its buttons. -->
{#each streamer.milestones as milestone (milestoneKey(milestone))}
  {@const reached = reachedOf(view, milestone)}
  {@const current = milestoneCurrent(view, milestone.kind)}
  <div class="flex max-w-md min-w-0 flex-col gap-1" data-points-goal={milestoneKey(milestone)}>
    <span class="flex flex-wrap items-center gap-1.5 text-xs">
      <Badge
        text={milestoneTitle(milestone, streamer.login)}
        meaning={BadgeMeaning.LABEL}
        icon={IconName.TARGET}
      />
      {#if reached}
        <Badge
          text={t.milestone_reached()}
          meaning={BadgeMeaning.DONE}
          icon={IconName.CIRCLE_CHECK}
          hint={t.milestone_reached_hint({ date: strong(formatDate(reached.reached_at, false)) })}
        />
      {/if}
      <span class="ms-auto flex items-center">
        <IconButton
          icon={IconName.EDIT}
          label={t.common_edit()}
          busy={false}
          disabled={false}
          variant={ButtonVariant.GHOST}
          size={ButtonSize.SM}
          onclick={() => onedit(milestone)}
        />
        <IconButton
          icon={IconName.TRASH}
          label={t.confirm_remove()}
          busy={false}
          disabled={false}
          variant={ButtonVariant.DANGER_GHOST}
          size={ButtonSize.SM}
          onclick={() => onremove(milestone)}
        />
      </span>
    </span>
    <!-- ! A goal counts points or days, never minutes: its bar says its own two values; one not
         read yet (the channel's telemetry still missing) keeps the bar, empty, never no bar at
         all. -->
    <ProgressLine
      current={current === null ? 0 : Math.min(current, milestone.value)}
      required={milestone.value}
      stated={reached !== undefined}
      label={t.milestone_progress({
        current:
          current === null
            ? strong(EMPTY_VALUE)
            : milestoneValue(milestone.kind, current, streamer.login),
        required: strong(number(milestone.value)),
      })}
      layout={ProgressLayout.BESIDE}
      look={current === null ? ProgressLook.IDLE : dropLook(Boolean(view?.watching) && !reached)}
      fill={ProgressFill.POINTS}
    />
  </div>
{/each}
