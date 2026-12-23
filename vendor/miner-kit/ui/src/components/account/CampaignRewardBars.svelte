<script lang="ts">
  import { accountEarning } from "../../lib/accounts/account-state.utils";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import type { CampaignType } from "../../lib/bindings/CampaignType";
  import type { TimedDropType } from "../../lib/bindings/TimedDropType";
  import { minesDrop, rewardCount } from "../../lib/catalogue/campaign-progress.utils";
  import { shownName, t } from "../../lib/i18n/i18n.svelte";
  import { openRewardSheet } from "../../lib/state/sheets";
  import { ticker } from "../../lib/state/ticker.svelte";
  import { dropNeedsSub, dropSubsRequired } from "../../platform/drops";
  import SubRequiredBadge from "../catalogue/SubRequiredBadge.svelte";
  import { campaignFill } from "../ui/progress-fill.utils";
  import RewardRow from "./RewardRow.svelte";

  // ! Each reward of the campaign on its own row (`RewardRow`), the one in progress animated like
  // the Drops bars, each opening the campaign's sheet on it.
  type CampaignRewardBarsPropsType = {
    account: AccountSnapshotType;
    campaign: CampaignType;
    rewards: TimedDropType[];
  };

  let { account, campaign, rewards }: CampaignRewardBarsPropsType = $props();

  const earning = $derived(accountEarning(account, ticker.now));
</script>

<ul class="m-0 flex list-none flex-col gap-2 p-0" data-campaign-rewards={campaign.id}>
  {#each rewards as drop (drop.id)}
    {@const count = rewardCount(drop)}
    {@const benefit = drop.benefits.at(0)}
    <li>
      <RewardRow
        id={drop.id}
        name={drop.name}
        image={benefit?.image_url}
        imageName={benefit?.name ?? drop.name}
        kind={benefit?.kind}
        {count}
        farmed={earning && minesDrop(account, drop.id)}
        fill={campaignFill(campaign)}
        open={{
          label: t.reward_open_campaign({ campaign: shownName(campaign.name) }),
          open: () => openRewardSheet(campaign, account.id, drop.id),
        }}
      >
        {#snippet extra()}
          {#if dropNeedsSub(drop)}<SubRequiredBadge count={dropSubsRequired(drop)} />{/if}
        {/snippet}
      </RewardRow>
    </li>
  {/each}
</ul>
