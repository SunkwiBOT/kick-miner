<script lang="ts">
  import { linkNotice } from "../../lib/accounts/campaign-states.utils";
  import { refreshWhenBack } from "../../lib/accounts/refresh.utils";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import type { CampaignType } from "../../lib/bindings/CampaignType";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { followCampaignLink } from "../../lib/links/links.utils";
  import { campaignLinkUrl } from "../../platform/campaigns";
  import ExternalButton from "../ui/ExternalButton.svelte";
  import Notice from "../ui/Notice.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { NoticeTone } from "../ui/ui.constants";

  type LinkNoticePropsType = { account: AccountSnapshotType; campaign: CampaignType };

  let { account, campaign }: LinkNoticePropsType = $props();

  const notice = $derived(linkNotice(account, campaign));
  const linkUrl = $derived(campaignLinkUrl(campaign));
</script>

{#if notice}
  <Notice tone={NoticeTone.WARNING} text={notice.text} links={notice.links}>
    {#snippet actions()}
      {#if linkUrl}
        <ExternalButton
          url={linkUrl}
          follow={(event, url) => followCampaignLink(event, account.id, campaign.id, url)}
          label={t.campaign_link_game()}
          variant={ButtonVariant.OUTLINE}
          size={ButtonSize.SM}
          icon={IconName.LINK}
          onfollow={() => refreshWhenBack(account.id)}
        />
      {:else}
        <TextButton
          label={t.campaign_link_game()}
          icon={IconName.LINK}
          variant={ButtonVariant.OUTLINE}
          size={ButtonSize.SM}
          type={ButtonType.BUTTON}
          disabled={true}
          reason={t.campaign_link_none()}
        />
      {/if}
    {/snippet}
  </Notice>
{/if}
