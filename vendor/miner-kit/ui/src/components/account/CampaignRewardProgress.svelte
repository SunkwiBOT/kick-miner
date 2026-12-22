<script lang="ts">
  import { untrack } from "svelte";
  import { cn } from "$lib/utils";
  import { accountEarning } from "../../lib/accounts/account-state.utils";
  import { linkNotice } from "../../lib/accounts/campaign-states.utils";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import type { CampaignType } from "../../lib/bindings/CampaignType";
  import {
    countedRewards,
    currentReward,
    minesCampaign,
    shownRewards,
  } from "../../lib/catalogue/campaign-progress.utils";
  import { dropTotals } from "../../lib/catalogue/campaign.utils";
  import { number } from "../../lib/format.utils";
  import { shownName, t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { ticker } from "../../lib/state/ticker.svelte";
  import { linkMarker, strong } from "../../lib/text.utils";
  import { openRewardSheet } from "../../lib/state/sheets";
  import LinkWhy from "../catalogue/LinkWhy.svelte";
  import IconButton from "../ui/IconButton.svelte";
  import Part from "../ui/Part.svelte";
  import Parts from "../ui/Parts.svelte";
  import RichText from "../ui/RichText.svelte";
  import { ButtonSize, ButtonVariant } from "../ui/button.constants";
  import { RAISED_CLASSES } from "../ui/ui.constants";
  import CampaignBar from "./CampaignBar.svelte";
  import CampaignRewardBars from "./CampaignRewardBars.svelte";
  import { CampaignRewards } from "./campaign-rewards.constants";

  // ! A campaign's whole progress on its one bar (`CampaignBar`), then under it what `rewards`
  // asks: every reward's own bar, the same behind a toggle, or the reward in progress named. In a
  // row that is a button, only its own controls stand above it.
  type CampaignRewardProgressPropsType = {
    account: AccountSnapshotType;
    campaign: CampaignType;
    rewards: CampaignRewards;
  };

  let { account, campaign, rewards: under }: CampaignRewardProgressPropsType = $props();

  const rewards = $derived(shownRewards(account, campaign));
  const counted = $derived(countedRewards(rewards));
  const current = $derived(currentReward(account, counted));
  const notice = $derived(linkNotice(account, campaign, false));
  const farmed = $derived(
    accountEarning(account, ticker.now) && minesCampaign(account, campaign.id),
  );

  const campaignNotice = $derived(notice?.dropId === null ? notice : null);
  const toggles = $derived(under === CampaignRewards.FOLDS && rewards.length > 0);

  let open = $state(untrack(() => typeof notice?.dropId === "string"));
</script>

<div class="flex min-w-0 flex-col gap-1.5" data-campaign-progress={campaign.id}>
  <span class="flex min-w-0 items-center gap-2">
    <span class="min-w-0 flex-1">
      <CampaignBar {account} {campaign} rewards={counted} {current} {notice} {farmed} />
    </span>
    {#if campaignNotice || toggles}<span
        class={cn(RAISED_CLASSES, "flex shrink-0 items-center gap-2")}
      >
        {#if campaignNotice}<LinkWhy {account} {campaign} notice={campaignNotice} />{/if}
        {#if toggles}
          <IconButton
            icon={open ? IconName.UP : IconName.DOWN}
            label={t.campaign_rewards_toggle()}
            busy={false}
            disabled={false}
            variant={ButtonVariant.GHOST}
            size={ButtonSize.SM}
            expanded={open}
            onclick={() => (open = !open)}
          />
        {/if}
      </span>{/if}
  </span>
  {#if under === CampaignRewards.STEP && current}
    {@const totals = dropTotals(current)}
    <span class="min-w-0" data-campaign-step>
      <Parts class="text-xs text-muted-foreground">
        <Part>
          <!-- ! The reward in progress opens its campaign's sheet on it, as its row does. -->
          <RichText
            text={t.campaign_step({
              current: strong(number(counted.indexOf(current) + 1)),
              total: strong(number(counted.length)),
              reward: linkMarker(0),
            })}
            links={[
              {
                label: shownName(current.name),
                open: () => openRewardSheet(campaign, account.id, current.id),
              },
            ]}
          />
        </Part><Part>
          <RichText
            text={t.campaign_progress({
              current: strong(number(Math.floor(Math.min(totals.current, totals.required)))),
              required: strong(number(totals.required)),
            })}
          />
        </Part>
      </Parts>
    </span>
  {:else if under === CampaignRewards.LIST || (toggles && open)}
    <div class={RAISED_CLASSES}>
      <CampaignRewardBars {account} {campaign} {rewards} {notice} />
    </div>
  {/if}
</div>
