<script lang="ts">
  import { accountEarning } from "../../lib/accounts/account-state.utils";
  import type { LinkNoticeType } from "../../lib/accounts/campaign-states.utils";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import type { CampaignType } from "../../lib/bindings/CampaignType";
  import type { TimedDropType } from "../../lib/bindings/TimedDropType";
  import { minesDrop } from "../../lib/catalogue/campaign-progress.utils";
  import { dropTotals } from "../../lib/catalogue/campaign.utils";
  import { shownName, t } from "../../lib/i18n/i18n.svelte";
  import { openRewardSheet } from "../../lib/state/sheets";
  import { ticker } from "../../lib/state/ticker.svelte";
  import LinkWhy from "../catalogue/LinkWhy.svelte";
  import { campaignFill } from "../ui/progress-fill.utils";
  import RewardRow from "./RewardRow.svelte";

  // ! Each reward of the campaign on its own row (`RewardRow`), the one in progress animated like
  // the Drops bars, each opening the campaign's sheet on it; the reward a notice is about carries
  // it as its « Why? ».
  type CampaignRewardBarsPropsType = {
    account: AccountSnapshotType;
    campaign: CampaignType;
    rewards: TimedDropType[];
    notice: LinkNoticeType | null;
  };

  let { account, campaign, rewards, notice }: CampaignRewardBarsPropsType = $props();

  const earning = $derived(accountEarning(account, ticker.now));
</script>

<ul class="m-0 flex list-none flex-col gap-2 p-0" data-campaign-rewards={campaign.id}>
  {#each rewards as drop (drop.id)}
    {@const totals = dropTotals(drop)}
    {@const benefit = drop.benefits.at(0)}
    <li>
      <RewardRow
        id={drop.id}
        name={drop.name}
        image={benefit?.image_url}
        imageName={benefit?.name ?? drop.name}
        kind={benefit?.kind}
        current={totals.current}
        required={totals.required}
        farmed={earning && minesDrop(account, drop.id)}
        fill={campaignFill(campaign)}
        open={{
          label: t.reward_open_campaign({ campaign: shownName(campaign.name) }),
          open: () => openRewardSheet(campaign, account.id, drop.id),
        }}
      >
        {#snippet extra()}
          {#if notice && notice.dropId === drop.id}<LinkWhy {account} {campaign} {notice} />{/if}
        {/snippet}
      </RewardRow>
    </li>
  {/each}
</ul>
