<script lang="ts">
  import { accountUnread } from "../../../lib/accounts/places.utils";
  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import { PLATFORM_PLACES } from "../../../platform/page-views";
  import type { CampaignType } from "../../../lib/bindings/CampaignType";
  import type { RewardType } from "../../../lib/catalogue/campaign.utils";
  import { refreshWhenBack } from "../../../lib/accounts/refresh.utils";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { categoryLine, lineCategories } from "../../../lib/catalogue/categories.utils";
  import EmptyState from "../../ui/EmptyState.svelte";
  import ExternalButton from "../../ui/ExternalButton.svelte";
  import List from "../../ui/List.svelte";
  import ListRow from "../../ui/ListRow.svelte";
  import Panel from "../../ui/Panel.svelte";
  import RewardThumb from "../../ui/RewardThumb.svelte";
  import TextButton from "../../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../../ui/button.constants";
  import { IconName } from "../../../lib/icons.constants";
  import { ThumbSize } from "../../ui/picture.constants";
  import { followCampaignLink } from "../../../lib/links/links.utils";
  import { campaignLinkUrl } from "../../../platform/campaigns";

  type InventoryWaitingLinkTabPropsType = {
    account: AccountSnapshotType;
    waitingLink: RewardType[];
    onopen: (campaign: CampaignType) => void;
  };

  let { account, waitingLink, onopen }: InventoryWaitingLinkTabPropsType = $props();
</script>

<Panel
  title={t.inventory_waiting_link()}
  count={waitingLink.length}
  description={t.badge_hint_not_linked()}
>
  {#if waitingLink.length === 0}
    <EmptyState
      text={accountUnread(account, PLATFORM_PLACES) ?? t.inventory_empty_waiting_link()}
    />
  {:else}
    <List>
      {#each waitingLink as item (item.drop.id)}
        <ListRow
          title={item.drop.name}
          subtitle={categoryLine(item.campaign.category, [item.campaign.name])}
          categories={lineCategories(item.campaign.category)}
          onopen={() => onopen(item.campaign)}
          muted={false}
        >
          {#snippet lead()}<RewardThumb {item} size={ThumbSize.MD} />{/snippet}
          {#snippet trailing()}
            {@const linkUrl = campaignLinkUrl(item.campaign)}
            {#if linkUrl}
              <ExternalButton
                url={linkUrl}
                follow={(event, linkUrl) =>
                  followCampaignLink(event, account.id, item.campaign.id, linkUrl)}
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
        </ListRow>
      {/each}
    </List>
  {/if}
</Panel>
