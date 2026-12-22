<script lang="ts">
  import { PictureExemption } from "../ui/picture.constants";
  import type { BenefitType } from "../../lib/bindings/BenefitType";
  import { BenefitKind } from "../../lib/bindings/BenefitKind";
  import type { CampaignType } from "../../lib/bindings/CampaignType";
  import type { TimedDropType } from "../../lib/bindings/TimedDropType";
  import { dropTotals, watchText } from "../../lib/catalogue/campaign.utils";
  import { dropDone } from "../../platform/drops";
  import { CLAIMED_VIEW, READY_VIEW } from "../../lib/badge-views.constants";
  import { badgeProps } from "../../lib/badge-views.utils";
  import { shortDuration } from "../../lib/format.utils";
  import { shownName, t } from "../../lib/i18n/i18n.svelte";
  import { MINUTE_MS } from "../../lib/time/time.constants";
  import { cn } from "$lib/utils";
  import ActionButton from "../ui/ActionButton.svelte";
  import Badge from "../ui/Badge.svelte";
  import Icon from "../ui/Icon.svelte";
  import IconButton from "../ui/IconButton.svelte";
  import ProgressLine from "../ui/ProgressLine.svelte";
  import { campaignFill } from "../ui/progress-fill.utils";
  import { dropLook, ProgressLayout } from "../ui/ui.constants";
  import RichText from "../ui/RichText.svelte";
  import { BadgeLook } from "../ui/badge.constants";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { IconName } from "../../lib/icons.constants";
  import { RewardState, TILE_BADGE_CLASS } from "./rewards.constants";
  import { rewardKindName } from "../../lib/accounts/reward-priority.utils";

  type RewardTilesPropsType = {
    campaign: CampaignType;
    ignored: string[];
    onclaim?: (instanceId: string) => Promise<boolean>;
    onignore?: (dropId: string, ignored: boolean) => Promise<unknown>;
    mined: (dropId: string) => boolean;
    // ! The reward the sheet was opened from (its row elsewhere): marked, and scrolled to.
    highlight: string | null;
  };

  let { campaign, ignored, onclaim, onignore, mined, highlight }: RewardTilesPropsType = $props();

  const reveal = (tile: HTMLElement): void => tile.scrollIntoView({ block: "nearest" });

  let claiming = $state<string | null>(null);
  let claimedHere = $state<string[]>([]);
  let brokenImages = $state<string[]>([]);

  const showImage = (url: string | null | undefined): url is string =>
    !!url && !brokenImages.includes(url);

  const markBroken = (event: Event): void => {
    const { src } = event.currentTarget as HTMLImageElement;

    brokenImages = [...brokenImages, src];
  };
  let toggling = $state<string | null>(null);

  const stateOf = (drop: TimedDropType): RewardState => {
    const claimedNow = drop.instance_id !== undefined && claimedHere.includes(drop.instance_id);

    if (dropDone(drop) || claimedNow) {
      return RewardState.CLAIMED;
    }

    if (drop.claimable && !claimedNow) {
      return RewardState.READY;
    }

    if (ignored.includes(drop.id)) {
      return RewardState.SKIPPED;
    }

    return campaign.in_inventory || drop.current_minutes > 0
      ? RewardState.IN_PROGRESS
      : RewardState.TO_EARN;
  };

  const requirement = (drop: TimedDropType): string => {
    if (ignored.includes(drop.id)) {
      return t.reward_ignored();
    }

    return drop.required_minutes > 0
      ? watchText(shortDuration(drop.required_minutes * MINUTE_MS))
      : t.reward_watch_stream();
  };

  const kindHint = (benefit: BenefitType): string | undefined =>
    benefit.kind === BenefitKind.IN_GAME_ITEM ? t.badge_hint_item() : undefined;

  const claim = async (instanceId: string): Promise<void> => {
    if (!onclaim) {
      return;
    }

    claiming = instanceId;

    if (await onclaim(instanceId)) {
      claimedHere = [...claimedHere, instanceId];
    }

    claiming = null;
  };

  const toggleIgnored = async (dropId: string): Promise<void> => {
    if (!onignore) {
      return;
    }

    toggling = dropId;
    await onignore(dropId, !ignored.includes(dropId));
    toggling = null;
  };
</script>

<!-- ! The tile's floor is the width its badges and claim button need on one line in every language. -->
<div class="grid grid-cols-[repeat(auto-fill,minmax(136px,1fr))] gap-2.5">
  {#each campaign.drops as d (d.id)}
    {@const state = stateOf(d)}
    {@const benefit = d.benefits.at(0)}
    {@const kind = benefit?.kind ? rewardKindName(benefit.kind) : null}
    <div
      class={cn(
        "group flex flex-col overflow-hidden rounded-md bg-background ring-1 ring-border",
        state === RewardState.CLAIMED && "ring-success-emphasis/60",
        state === RewardState.READY && "ring-2 ring-primary",
        highlight === d.id && "bg-primary/10 ring-2 ring-primary",
      )}
      data-reward-tile={d.id}
      data-reward-highlight={highlight === d.id ? "" : undefined}
      {@attach highlight === d.id && reveal}
    >
      <span class="relative grid aspect-square place-items-center bg-muted text-muted-foreground">
        {#if benefit && showImage(benefit.image_url)}<img
            data-picture-exempt={PictureExemption.IN_TILE}
            class={cn(
              "size-full object-contain p-2",
              state === RewardState.SKIPPED && "opacity-40 grayscale",
            )}
            src={benefit.image_url}
            alt=""
            loading="lazy"
            onerror={markBroken}
          />{:else}<Icon name={IconName.GIFT} size={28} />{/if}
        {#if state === RewardState.CLAIMED || state === RewardState.READY}
          <span
            class="absolute top-1.5 left-1.5 flex max-w-[calc(100%-0.75rem)] flex-col items-start gap-1"
          >
            {#if state === RewardState.CLAIMED}<Badge
                {...badgeProps(CLAIMED_VIEW)}
              />{:else if state === RewardState.READY}<Badge {...badgeProps(READY_VIEW)} />{/if}
          </span>
        {/if}
        {#if onignore && state !== RewardState.CLAIMED && state !== RewardState.READY}
          <span
            class={cn(
              "absolute top-1.5 right-1.5 rounded-md bg-background/85 opacity-0 transition-opacity group-focus-within:opacity-100 group-hover:opacity-100",
              ignored.includes(d.id) && "opacity-100",
            )}
          >
            <IconButton
              icon={ignored.includes(d.id) ? IconName.EYE : IconName.EYE_OFF}
              label={ignored.includes(d.id) ? t.reward_unignore() : t.reward_ignore()}
              busy={toggling === d.id}
              disabled={toggling !== null}
              variant={ButtonVariant.GHOST}
              size={ButtonSize.SM}
              onclick={() => toggleIgnored(d.id)}
            />
          </span>
        {/if}
      </span>
      <span class="flex flex-1 flex-col items-center gap-1.5 p-2 text-center">
        <span class="line-clamp-2 text-xs leading-tight font-semibold">{shownName(d.name)}</span>
        {#if kind}<Badge
            text={kind}
            meaning={BadgeLook.REWARD_KIND}
            hint={benefit ? kindHint(benefit) : undefined}
            class={TILE_BADGE_CLASS}
          />{/if}
        <span class="mt-auto flex w-full flex-col items-center gap-1">
          {#if state === RewardState.IN_PROGRESS}
            {@const totals = dropTotals(d)}
            <ProgressLine
              current={totals.current}
              required={totals.required}
              layout={ProgressLayout.CENTRED}
              look={dropLook(mined(d.id))}
              fill={campaignFill(campaign)}
            />
          {:else if state === RewardState.READY && campaign.linked === false}
            <small class="text-tiny text-muted-foreground">{t.badge_hint_not_linked()}</small>
          {:else if state === RewardState.READY && d.instance_id && onclaim}
            {@const instanceId = d.instance_id}
            <ActionButton
              icon={IconName.GIFT}
              label={t.reward_claim()}
              busyLabel={t.campaign_claiming()}
              busy={claiming === instanceId}
              disabled={claiming !== null}
              variant={ButtonVariant.PRIMARY}
              size={ButtonSize.SM}
              type={ButtonType.BUTTON}
              class="w-full px-2"
              onclick={() => claim(instanceId)}
            />
          {:else if state === RewardState.TO_EARN || state === RewardState.SKIPPED}
            <small class="text-tiny text-muted-foreground">
              <RichText text={requirement(d)} />
            </small>
          {/if}
        </span>
      </span>
    </div>
  {/each}
</div>
