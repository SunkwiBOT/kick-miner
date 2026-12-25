<script lang="ts">
  import { userPaused } from "../lib/accounts/account-state.utils";
  import { placeFacts, placesNotice } from "../lib/accounts/places.utils";
  import { AccountStatus } from "../lib/bindings/AccountStatus";
  import type { AccountSnapshotType } from "../lib/bindings/AccountSnapshotType";
  import { NoticeKey } from "../lib/bindings/NoticeKey";
  import { IconName } from "../lib/icons.constants";
  import { t } from "../lib/i18n/i18n.svelte";
  import { requestAddChannel } from "../lib/points/add-channel.svelte";
  import { ticker } from "../lib/state/ticker.svelte";
  import { PLATFORM_PLACES } from "../platform/page-views";
  import { supportOffer } from "../platform/support";
  import SupportOfferButtons from "./SupportOfferButtons.svelte";
  import DismissibleNotice from "./ui/DismissibleNotice.svelte";
  import TextButton from "./ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "./ui/button.constants";
  import { NoticeTone } from "./ui/ui.constants";

  // ! The free points places' tip of a farming account (`AccountSlotsNotice`), or with `help` its
  // « ? » in the account's heading once closed.
  type FreePlacesNoticePropsType = { account: AccountSnapshotType; help?: boolean };

  let { account, help = false }: FreePlacesNoticePropsType = $props();

  const offer = $derived(supportOffer?.(account) ?? null);
  const notice = $derived(
    account.slots.length > 0 &&
      account.status !== AccountStatus.LOGIN_REQUIRED &&
      !userPaused(account.settings, ticker.now)
      ? placesNotice(placeFacts(account, PLATFORM_PLACES), PLATFORM_PLACES, offer)
      : null,
  );
</script>

<!-- ! Every action this notice offers, together inside its frame under the sentence, where the eye
     ends it, as on the overview's free place. -->
{#snippet actions()}
  {#if offer}<SupportOfferButtons {offer} />{/if}
  <TextButton
    label={t.channel_points_add_title()}
    icon={IconName.PLUS}
    variant={ButtonVariant.OUTLINE}
    size={ButtonSize.SM}
    type={ButtonType.BUTTON}
    disabled={false}
    onclick={() => requestAddChannel(account.id)}
  />
{/snippet}

{#if notice}
  <DismissibleNotice
    accounts={[account]}
    notice={NoticeKey.FREE_PLACES}
    tone={NoticeTone.TIP}
    label={notice.title}
    title={notice.title}
    text={notice.text}
    links={notice.links(account.id)}
    {actions}
    {help}
  />
{/if}
