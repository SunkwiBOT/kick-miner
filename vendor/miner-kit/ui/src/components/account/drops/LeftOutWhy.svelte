<script lang="ts">
  import { CampaignState } from "../../../lib/accounts/campaign-groups.constants";
  import type { AccountCampaignType } from "../../../lib/accounts/campaign-groups.utils";
  import {
    type CampaignStateViewType,
    campaignStateView,
  } from "../../../lib/accounts/campaign-states.utils";
  import { leftOutSetting } from "../../../lib/accounts/left-out.utils";
  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { IconName } from "../../../lib/icons.constants";
  import { ticker } from "../../../lib/state/ticker.svelte";
  import LinkGameButton from "../../catalogue/LinkGameButton.svelte";
  import TextButton from "../../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../../ui/button.constants";
  import WhyBadge from "../WhyBadge.svelte";

  // ! « Why? » of a campaign kept out of the queue: its reason, then the way to the setting that
  // decides it or to the publisher account it asks for. `chosen`: what gave it a row all the same.
  type LeftOutWhyPropsType = {
    account: AccountSnapshotType;
    entry: AccountCampaignType;
    chosen?: CampaignStateViewType;
  };

  let { account, entry, chosen }: LeftOutWhyPropsType = $props();

  const view = $derived(campaignStateView(entry, ticker.now));
  const openSetting = $derived(leftOutSetting(account, entry));
  const unlinked = $derived(entry.state === CampaignState.NOT_LINKED);
</script>

{#snippet action()}
  {#if openSetting}
    <TextButton
      label={t.overview_open_setting()}
      icon={IconName.SETTINGS}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.SM}
      type={ButtonType.BUTTON}
      disabled={false}
      onclick={openSetting}
    />
  {/if}
  {#if unlinked}<LinkGameButton {account} campaign={entry.campaign} />{/if}
{/snippet}

<WhyBadge
  title={t.queue_why_skipped()}
  reasons={chosen ? [chosen] : [view]}
  delays={chosen ? [view] : []}
  action={openSetting || unlinked ? action : undefined}
/>
