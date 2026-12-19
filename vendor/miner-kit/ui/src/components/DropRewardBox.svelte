<script lang="ts">
  import { cn } from "$lib/utils";
  import { accountEarning } from "../lib/accounts/account-state.utils";
  import type { AccountSnapshotType } from "../lib/bindings/AccountSnapshotType";
  import type { DropProgressViewType } from "../lib/bindings/DropProgressViewType";
  import type { MinerKind } from "../lib/bindings/MinerKind";
  import { campaignOf } from "../lib/catalogue/catalogue.svelte";
  import { MINER_MEANINGS } from "../lib/events/events.constants";
  import { shownName } from "../lib/i18n/i18n.svelte";
  import { openCampaignSheet } from "../lib/state/sheets";
  import { ticker } from "../lib/state/ticker.svelte";
  import { dropPeriods } from "../platform/drops";
  import ProgressLine from "./ui/ProgressLine.svelte";
  import RichText from "./ui/RichText.svelte";
  import Thumb from "./ui/Thumb.svelte";
  import { PictureKind, ThumbSize } from "./ui/picture.constants";
  import { meaningFill } from "./ui/progress-fill.utils";
  import { dropLook, ProgressLayout } from "./ui/ui.constants";

  // ! The reward being farmed on its own panel (picture, name, bar), opening its campaign's
  // details when the campaign is known. `campaignName`: where nothing above names the campaign.
  type DropRewardBoxPropsType = {
    account: AccountSnapshotType;
    progress: DropProgressViewType;
    miner: MinerKind;
    campaignName: boolean;
    disabled: boolean;
  };

  let { account, progress, miner, campaignName, disabled }: DropRewardBoxPropsType = $props();

  const campaign = $derived(campaignOf(account, progress.campaign_id));
  const drop = $derived(campaign?.drops.find((d) => d.id === progress.drop_id));
  const periods = $derived(drop ? dropPeriods(drop) : null);
  const classes = "flex w-full min-w-0 items-center gap-2.5 rounded-lg border bg-muted/50 p-2";
</script>

{#snippet reward()}
  <Thumb
    src={drop?.benefits.at(0)?.image_url ?? progress.image_url}
    kind={PictureKind.TILE}
    size={ThumbSize.MD}
    fallback={{ name: drop?.benefits.at(0)?.name ?? progress.drop_name }}
  />
  <div class="flex min-w-0 flex-1 flex-col gap-1">
    <span class="flex min-w-0 items-baseline gap-2">
      <span class="truncate text-xs font-semibold">{shownName(progress.drop_name)}</span>
      {#if campaignName}<span class="truncate text-xs text-muted-foreground" translate="no">
          {shownName(progress.campaign_name)}
        </span>{/if}
      {#if periods}<span class="shrink-0 text-hint text-muted-foreground">
          <RichText text={periods} />
        </span>{/if}
    </span>
    <ProgressLine
      current={progress.current_minutes}
      required={progress.required_minutes}
      layout={ProgressLayout.BESIDE}
      look={dropLook(accountEarning(account, ticker.now))}
      fill={meaningFill(MINER_MEANINGS[miner])}
    />
  </div>
{/snippet}

{#if campaign}
  {@const known = campaign}
  <button
    class={cn(classes, "text-left transition-colors enabled:hover:bg-accent")}
    type="button"
    {disabled}
    data-drop-reward={progress.campaign_id}
    onclick={() => openCampaignSheet(known, account.id)}
  >
    {@render reward()}
  </button>
{:else}
  <div class={classes} data-drop-reward={progress.campaign_id}>
    {@render reward()}
  </div>
{/if}
