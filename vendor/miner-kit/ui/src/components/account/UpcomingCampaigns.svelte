<script lang="ts">
  import { cn } from "$lib/utils";
  import { leftOutCampaigns } from "../../lib/accounts/campaign-groups.utils";
  import {
    farmOrder,
    queueLines,
    QueueLineKind,
    skippedCampaigns,
  } from "../../lib/accounts/farm-order.utils";
  import { skippedList, skippedOpen } from "../../lib/accounts/skipped-shown.svelte";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import type { CampaignType } from "../../lib/bindings/CampaignType";
  import { campaignsOf } from "../../lib/catalogue/catalogue.svelte";
  import { number } from "../../lib/format.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { openCampaignSheet } from "../../lib/state/sheets";
  import List from "../ui/List.svelte";
  import RichText from "../ui/RichText.svelte";
  import { ROW_HOVER_CLASSES, ROW_SURFACE_CLASSES } from "../ui/ui.constants";
  import { QUEUE_PREVIEW } from "./account.constants";
  import SkippedFold from "./drops/SkippedFold.svelte";
  import SkippedToggle from "./drops/SkippedToggle.svelte";
  import QueueCampaign from "./QueueCampaign.svelte";

  // ! What comes next for the Drop's place: the queue as its own page lists it, its first
  // `QUEUE_PREVIEW` campaigns and the skipped ones among them; the one farmed now is the place's own
  // « Now », never listed here.
  type UpcomingCampaignsPropsType = { account: AccountSnapshotType; empty: string };

  let { account, empty }: UpcomingCampaignsPropsType = $props();

  const LEAD_CLASS = "w-4";

  const rows = $derived.by(() => {
    const farmed = new Set(account.slots.map((slot) => slot.drop?.campaign_id));

    return farmOrder(account).filter(({ id }) => !farmed.has(id));
  });
  const leftOut = $derived(leftOutCampaigns(account, campaignsOf(account)));
  const skipped = $derived(skippedCampaigns(account, rows, leftOut));
  const lines = $derived(
    queueLines(rows, skipped, (id) => skippedOpen(account, id), QUEUE_PREVIEW),
  );
  const shown = $derived(
    skippedList.shown ? lines : lines.filter((line) => line.kind === QueueLineKind.CAMPAIGN),
  );
  const places = $derived(new Map(rows.map(({ id }, index) => [id, index + 1])));
  // ! Those of the groups listed here: the ones further down the queue are not.
  const count = $derived(
    lines.reduce(
      (sum, line) => sum + (line.kind === QueueLineKind.FOLD ? line.entries.length : 0),
      0,
    ),
  );

  const open = (campaign: CampaignType): void => openCampaignSheet(campaign, account.id);
</script>

<div class="mt-1 flex flex-wrap items-center justify-between gap-2">
  <h3 class="text-xs font-semibold tracking-wide text-muted-foreground uppercase">
    {t.overview_next()}
  </h3>
  <SkippedToggle {count} />
</div>
{#if rows.length === 0}
  <p class="text-hint text-muted-foreground" data-upcoming-empty><RichText text={empty} /></p>
{/if}
{#if shown.length > 0}
  <List>
    {#each shown as line (line.id)}
      {#if line.kind === QueueLineKind.FOLD}
        <div class="border-b last:border-b-0" role="listitem">
          <SkippedFold {account} fold={line} leadClass={LEAD_CLASS} />
        </div>
      {:else}
        {@const place = places.get(line.id)}
        <div
          class={cn(
            "flex min-h-13 items-center gap-3 border-b px-3 py-2.5 last:border-b-0 max-sm:gap-2",
            ROW_SURFACE_CLASSES,
            ROW_HOVER_CLASSES,
          )}
          role="listitem"
        >
          <span
            class={cn(LEAD_CLASS, "shrink-0 text-right text-xs text-muted-foreground tabular-nums")}
            data-row-rank={place}
          >
            {place === undefined ? "" : number(place)}
          </span>
          {#if line.kind === QueueLineKind.SKIPPED}
            <QueueCampaign
              {account}
              id={line.id}
              queued={null}
              left={line.entry}
              skipped={true}
              onopen={open}
            />
          {:else}
            <QueueCampaign
              {account}
              id={line.id}
              queued={line.queued}
              left={line.queued ? undefined : leftOut.get(line.id)}
              onopen={open}
            />
          {/if}
        </div>
      {/if}
    {/each}
  </List>
{/if}
