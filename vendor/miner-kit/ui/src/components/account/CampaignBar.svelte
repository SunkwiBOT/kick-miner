<script lang="ts">
  import { type LinkNoticeType } from "../../lib/accounts/campaign-states.utils";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import type { CampaignType } from "../../lib/bindings/CampaignType";
  import type { TimedDropType } from "../../lib/bindings/TimedDropType";
  import { campaignShare } from "../../lib/catalogue/campaign-share.utils";
  import { dropTotals } from "../../lib/catalogue/campaign.utils";
  import { formatPercent } from "../../lib/format.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { strong } from "../../lib/text.utils";
  import RichText from "../ui/RichText.svelte";
  import { campaignFill } from "../ui/progress-fill.utils";
  import { RAISED_CLASSES } from "../ui/ui.constants";
  import RewardSegment from "./RewardSegment.svelte";
  import { SegmentStage } from "./campaign-rewards.constants";

  // ! A campaign's whole progress as one bar, one stretch per counted reward, as long as its
  // minutes, then the whole in percent. Each stretch tells its reward when pointed at, pressed or
  // reached from the keyboard (Tab onto the bar, then the arrows, Home and End); the reward in
  // progress (`current`) carries the bar's moving tip while `farmed`, the bar grey while not. In a
  // row that is a button, the stretches stand above it; the percent is the bar's progress for
  // assistive tech.
  type CampaignBarPropsType = {
    account: AccountSnapshotType;
    campaign: CampaignType;
    rewards: TimedDropType[];
    current: TimedDropType | undefined;
    notice: LinkNoticeType | null;
    farmed: boolean;
  };

  let { account, campaign, rewards, current, notice, farmed }: CampaignBarPropsType = $props();

  const totals = $derived(rewards.map(dropTotals));
  const share = $derived(campaignShare(totals));

  // ! The stretch Tab lands on: the last one the keyboard reached, the reward in progress before.
  let reached = $state<string | null>(null);
  const focusable = $derived(
    rewards.some((drop) => drop.id === reached) ? reached : (current?.id ?? rewards[0]?.id),
  );

  const stageOf = (drop: TimedDropType, index: number): SegmentStage => {
    if (totals[index].required > 0 && totals[index].current >= totals[index].required) {
      return SegmentStage.DONE;
    }

    return drop.id === current?.id ? SegmentStage.NOW : SegmentStage.NEXT;
  };

  // ! The arrows follow the bar's direction: in a right-to-left language, → goes back.
  const STEPS: Record<string, (index: number, count: number, ahead: number) => number> = {
    ArrowRight: (index, _, ahead) => index + ahead,
    ArrowLeft: (index, _, ahead) => index - ahead,
    Home: () => 0,
    End: (_, count) => count - 1,
  };

  const move = (event: KeyboardEvent): void => {
    const step = STEPS[event.key];
    const bar = (event.currentTarget as HTMLElement).closest<HTMLElement>("[data-reward-segments]");

    if (!bar) {
      return;
    }

    const segments = [...bar.querySelectorAll<HTMLElement>("[data-reward-segment]")];
    const from = segments.findIndex((segment) => segment === document.activeElement);

    if (!step || from < 0) {
      return;
    }

    event.preventDefault();

    const ahead = getComputedStyle(bar).direction === "rtl" ? -1 : 1;
    const next =
      segments[Math.max(0, Math.min(segments.length - 1, step(from, segments.length, ahead)))];

    reached = next.dataset.rewardSegment ?? null;
    next.focus();
  };
</script>

<span class="flex min-w-0 items-center gap-2.5">
  <span
    class="{RAISED_CLASSES} flex min-w-0 flex-1 gap-(--segment-gap) [--segment-gap:0.1875rem]"
    role="group"
    aria-label={t.campaign_rewards_toggle()}
    data-reward-segments={campaign.id}
    data-fill={campaignFill(campaign)}
    data-idle={farmed ? undefined : ""}
  >
    {#each rewards as drop, index (drop.id)}
      <RewardSegment
        {account}
        {campaign}
        {drop}
        step={index + 1}
        steps={rewards.length}
        previous={rewards[index - 1]}
        stage={stageOf(drop, index)}
        moving={farmed && stageOf(drop, index) === SegmentStage.NOW}
        problem={notice?.dropId === drop.id ? notice : null}
        tabbable={drop.id === focusable}
        onmove={move}
      />
    {/each}
  </span>
  <span
    class="shrink-0 text-muted-foreground tabular-nums"
    role="progressbar"
    aria-valuemin={0}
    aria-valuemax={100}
    aria-valuenow={Math.round(share)}
    aria-label={campaign.name}
    data-campaign-percent
  >
    <RichText text={strong(formatPercent(share))} />
  </span>
</span>

<style>
  /* ! The reward type's own colour, as a Drop's or a badge's bar. */
  [data-fill="DROPS"] {
    --segment-color: var(--drops-emphasis);
  }

  [data-fill="BADGES"] {
    --segment-color: var(--badges-emphasis);
  }

  /* ! A campaign no slot farms right now is grey and still, as a Drop's bar. */
  [data-idle] {
    --segment-color: var(--muted-foreground);
  }
</style>
