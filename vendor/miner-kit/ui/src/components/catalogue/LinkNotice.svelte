<script lang="ts">
  import { linkNotice } from "../../lib/accounts/campaign-states.utils";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import type { CampaignType } from "../../lib/bindings/CampaignType";
  import { NoticeKey } from "../../lib/bindings/NoticeKey";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { noticeDismissed } from "../../lib/notices/notices.svelte";
  import DismissibleNotice from "../ui/DismissibleNotice.svelte";
  import { NoticeTone } from "../ui/ui.constants";
  import LinkGameButton from "./LinkGameButton.svelte";

  // ! Told inside the campaign's own sheet: its reward is named, never a link back to that sheet.
  // Closed (for its account, as every closable notice), it leaves its « ? » where it stood.
  type LinkNoticePropsType = { account: AccountSnapshotType; campaign: CampaignType };

  let { account, campaign }: LinkNoticePropsType = $props();

  const notice = $derived(linkNotice(account, campaign, true));
</script>

{#snippet actions()}<LinkGameButton {account} {campaign} />{/snippet}

{#snippet told(help: boolean)}
  {#if notice}<DismissibleNotice
      accounts={[account]}
      notice={NoticeKey.CAMPAIGN_LINK}
      tone={NoticeTone.WARNING}
      label={notice.dropId === null ? t.overview_why_campaign() : t.overview_why_reward()}
      text={notice.text}
      links={notice.links}
      {actions}
      {help}
    />{/if}
{/snippet}

{#if notice && noticeDismissed(account, NoticeKey.CAMPAIGN_LINK)}
  <span class="flex" data-link-notice-help>{@render told(true)}</span>
{:else}
  {@render told(false)}
{/if}
