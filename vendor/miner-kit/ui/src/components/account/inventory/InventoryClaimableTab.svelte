<script lang="ts">
  import { accountUnread } from "../../../lib/accounts/places.utils";
  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import { PLATFORM_PLACES } from "../../../platform/page-views";
  import type { CampaignType } from "../../../lib/bindings/CampaignType";
  import type { RewardType } from "../../../lib/catalogue/campaign.utils";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { AccountField, Page } from "../../../lib/state/state.constants";
  import { app } from "../../../lib/state/app.svelte";
  import { AppSettingRow, AppSettingsSection } from "../../../lib/state/routes.constants";
  import { openSetting } from "../../../lib/state/section-spy.svelte";
  import { linkMarker } from "../../../lib/text.utils";
  import { editsOf } from "../../../lib/state/edits.svelte";
  import { categoryLine, lineCategories } from "../../../lib/catalogue/categories.utils";
  import ActionButton from "../../ui/ActionButton.svelte";
  import EmptyState from "../../ui/EmptyState.svelte";
  import List from "../../ui/List.svelte";
  import ListRow from "../../ui/ListRow.svelte";
  import Panel from "../../ui/Panel.svelte";
  import RichText from "../../ui/RichText.svelte";
  import RewardThumb from "../../ui/RewardThumb.svelte";
  import Setting from "../../ui/Setting.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../../ui/button.constants";
  import { IconName } from "../../../lib/icons.constants";
  import { ThumbSize } from "../../ui/picture.constants";
  import { untrack } from "svelte";

  type InventoryClaimableTabPropsType = {
    account: AccountSnapshotType;
    claimable: RewardType[];
    claiming: string | null;
    claimingAll: boolean;
    onclaim: (instanceId: string) => void;
    onclaimall: () => void;
    onopen: (campaign: CampaignType) => void;
  };

  let {
    account,
    claimable,
    claiming,
    claimingAll,
    onclaim,
    onclaimall,
    onopen,
  }: InventoryClaimableTabPropsType = $props();

  const edits = editsOf(
    untrack(() => account.id),
    Page.ACCOUNT_DROPS,
  );

  const autoClaim = $derived(edits.applied(account.settings).drops.auto_claim);
  // ! Nothing to say where the account claims by itself, nor where its messages are off.
  const notified = $derived(
    !autoClaim && (app.snapshot?.settings.notifications.events.drop_ready ?? false),
  );

  const openDropReady = (): void =>
    openSetting(Page.SETTINGS, AppSettingsSection.NOTIFICATIONS, AppSettingRow.DROP_READY);

  const setAutoClaim = (value: boolean): void => {
    edits.set(AccountField.AUTO_CLAIM, (settings) => (settings.drops.auto_claim = value));
  };
</script>

<Panel title={t.inventory_claimable()} count={claimable.length}>
  {#snippet actions()}
    {#if claimable.length > 1}
      <ActionButton
        icon={IconName.GIFT}
        label={t.inventory_claim_all()}
        busyLabel={t.campaign_claiming()}
        busy={claimingAll}
        disabled={claiming !== null}
        variant={ButtonVariant.PRIMARY}
        size={ButtonSize.SM}
        type={ButtonType.BUTTON}
        onclick={onclaimall}
      />
    {/if}
  {/snippet}
  <Setting
    title={t.account_drops_auto_claim()}
    description={t.drops_auto_claim_hint()}
    checked={autoClaim}
    disabled={false}
    onchange={setAutoClaim}
  />
  {#if notified}
    <p class="pb-3 text-hint text-muted-foreground" data-drop-ready-note>
      <RichText
        text={t.inventory_ready_notice({ setting: linkMarker(0) })}
        links={[{ label: t.notify_drop_ready(), open: openDropReady }]}
      />
    </p>
  {/if}
  {#if claimable.length === 0}
    <EmptyState text={accountUnread(account, PLATFORM_PLACES) ?? t.inventory_empty_claimable()} />
  {:else}
    <List>
      {#each claimable as item (item.drop.id)}
        {@const instanceId = item.drop.instance_id ?? ""}
        <ListRow
          title={item.drop.name}
          subtitle={categoryLine(item.campaign.category, [item.campaign.name])}
          categories={lineCategories(item.campaign.category)}
          onopen={() => onopen(item.campaign)}
          muted={false}
        >
          {#snippet lead()}<RewardThumb {item} size={ThumbSize.MD} />{/snippet}
          {#snippet trailing()}
            <ActionButton
              icon={IconName.GIFT}
              label={t.reward_claim()}
              busyLabel={t.campaign_claiming()}
              busy={claiming === instanceId}
              disabled={claimingAll || (claiming !== null && claiming !== instanceId)}
              variant={ButtonVariant.PRIMARY}
              size={ButtonSize.SM}
              type={ButtonType.BUTTON}
              onclick={() => onclaim(instanceId)}
            />
          {/snippet}
        </ListRow>
      {/each}
    </List>
  {/if}
</Panel>
