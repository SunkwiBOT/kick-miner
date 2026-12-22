<script lang="ts">
  import { type LinkNoticeType, linkNoticeView } from "../../lib/accounts/campaign-states.utils";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import type { CampaignType } from "../../lib/bindings/CampaignType";
  import { t } from "../../lib/i18n/i18n.svelte";
  import WhyBadge from "../account/WhyBadge.svelte";
  import LinkGameButton from "./LinkGameButton.svelte";

  // ! A reward's or a campaign's link problem in a list: the compact « Why? », its bubble holding
  // the message and « Link the publisher account », never a notice box. Only the campaign's own
  // sheet tells it as its notice (`LinkNotice`).
  type LinkWhyPropsType = {
    account: AccountSnapshotType;
    campaign: CampaignType;
    notice: LinkNoticeType;
  };

  let { account, campaign, notice }: LinkWhyPropsType = $props();
</script>

<WhyBadge
  title={notice.dropId === null ? t.overview_why_campaign() : t.overview_why_reward()}
  reasons={[linkNoticeView(notice)]}
  delays={[]}
>
  {#snippet action()}<LinkGameButton {account} {campaign} />{/snippet}
</WhyBadge>
