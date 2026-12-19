<script lang="ts">
  import { cn } from "$lib/utils";
  import { accountEarning } from "../../lib/accounts/account-state.utils";
  import { ignoredRewardIds } from "../../lib/accounts/exclusions.utils";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import type { CampaignType } from "../../lib/bindings/CampaignType";
  import { minesDrop } from "../../lib/catalogue/campaign-progress.utils";
  import { dropTotals } from "../../lib/catalogue/campaign.utils";
  import { shownName } from "../../lib/i18n/i18n.svelte";
  import { ticker } from "../../lib/state/ticker.svelte";
  import ProgressLine from "../ui/ProgressLine.svelte";
  import Thumb from "../ui/Thumb.svelte";
  import { PictureKind, ThumbSize } from "../ui/picture.constants";
  import { campaignFill } from "../ui/progress-fill.utils";
  import { dropLook, ProgressLayout } from "../ui/ui.constants";

  // ! Every reward of the campaign being farmed, each with its own bar, the one in progress
  // animated like the Drops bars; an ignored one is left out.
  type CampaignRewardBarsPropsType = { account: AccountSnapshotType; campaign: CampaignType };

  let { account, campaign }: CampaignRewardBarsPropsType = $props();

  const drops = $derived.by(() => {
    const ignored = ignoredRewardIds(account.settings.exclusions);

    return campaign.drops
      .filter((drop) => !ignored.includes(drop.id))
      .toSorted((a, b) => a.required_minutes - b.required_minutes);
  });
  const earning = $derived(accountEarning(account, ticker.now));
</script>

<ul class="m-0 flex list-none flex-col gap-2 p-0" data-campaign-rewards={campaign.id}>
  {#each drops as drop (drop.id)}
    {@const totals = dropTotals(drop)}
    {@const farmed = earning && minesDrop(account, drop.id)}
    <li
      class={cn(
        "flex items-center gap-2.5 rounded-lg border p-2",
        farmed ? "border-primary/50 bg-primary/10" : "bg-muted/40",
      )}
    >
      <Thumb
        src={drop.benefits.at(0)?.image_url}
        kind={PictureKind.TILE}
        size={ThumbSize.MD}
        fallback={{ name: drop.benefits.at(0)?.name ?? drop.name }}
      />
      <span class="flex min-w-0 flex-1 flex-col gap-1">
        <span class="truncate text-xs font-semibold" translate="no">{shownName(drop.name)}</span>
        <ProgressLine
          current={Math.min(totals.current, totals.required)}
          required={totals.required}
          layout={ProgressLayout.BESIDE}
          look={dropLook(farmed)}
          fill={campaignFill(campaign)}
        />
      </span>
    </li>
  {/each}
</ul>
