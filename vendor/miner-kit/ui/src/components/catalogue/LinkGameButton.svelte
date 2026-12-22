<script lang="ts">
  import { refreshWhenBack } from "../../lib/accounts/refresh.utils";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import type { CampaignType } from "../../lib/bindings/CampaignType";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { followCampaignLink } from "../../lib/links/links.utils";
  import { campaignLinkUrl } from "../../platform/campaigns";
  import ExternalButton from "../ui/ExternalButton.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";

  // ! What an unlinked campaign asks for: its publisher's page to link the game account, or why
  // none can be opened from here.
  type LinkGameButtonPropsType = { account: AccountSnapshotType; campaign: CampaignType };

  let { account, campaign }: LinkGameButtonPropsType = $props();

  const linkUrl = $derived(campaignLinkUrl(campaign));
</script>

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
