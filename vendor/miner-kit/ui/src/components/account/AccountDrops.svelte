<script lang="ts">
  import { accountAlert } from "../../platform/accounts";
  import { PLATFORM_PLACES } from "../../platform/page-views";
  import { farmsCampaigns, openCampaignMasters } from "../../lib/accounts/farm-switches";
  import AccountSaveBar from "./AccountSaveBar.svelte";
  import AccountInventory from "./AccountInventory.svelte";
  import { INVENTORY_TAB_PARAM, InventoryTab } from "../../lib/accounts/accounts.constants";
  import {
    CAMPAIGN_FACET_FILTER,
    CAMPAIGN_GROUP_PARAM,
    CAMPAIGN_GROUPS,
    CampaignGroup,
  } from "../../lib/accounts/campaign-groups.constants";
  import {
    accountCampaigns,
    FACET_KEYS,
    visibleGroups,
  } from "../../lib/accounts/campaign-groups.utils";
  import { groupOptions, groupsCount } from "../../lib/accounts/campaign-states.utils";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import type { CampaignType } from "../../lib/bindings/CampaignType";
  import { campaignsOf } from "../../lib/catalogue/catalogue.svelte";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { app } from "../../lib/state/app.svelte";
  import { openFilter, openSearch, openTab, showTab } from "../../lib/state/router";
  import {
    AccountDropsTab,
    AccountSettingsSection,
    RouteParam,
  } from "../../lib/state/routes.constants";
  import { openSettingsSection } from "../../lib/state/section-spy.svelte";
  import { openCampaignSheet } from "../../lib/state/sheets";
  import { PAGE_ICONS, Page } from "../../lib/state/state.constants";
  import type { TabGroupType } from "../../lib/state/tabs.utils";
  import { personMarker } from "../../lib/text.utils";
  import TextButton from "../ui/TextButton.svelte";
  import FeatureOff from "../ui/FeatureOff.svelte";
  import Notice from "../ui/Notice.svelte";
  import PageBody from "../ui/PageBody.svelte";
  import Panel, { type PanelFoldType } from "../ui/Panel.svelte";
  import Segmented from "../ui/Segmented.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { IconName } from "../../lib/icons.constants";
  import { NoticeTone } from "../ui/ui.constants";
  import CopyFromDialog from "./CopyFromDialog.svelte";
  import DropsOrderTab from "./drops/DropsOrderTab.svelte";
  import ExclusionModules from "./exclusions/ExclusionModules.svelte";
  import FarmPriorityList from "./farm/FarmPriorityList.svelte";
  import PriorityCategories from "./farm/PriorityCategories.svelte";
  import CategoryPicker from "./CategoryPicker.svelte";
  import { editPriorityCategories } from "../../lib/accounts/drops-edits.utils";
  import { farmOrder } from "../../lib/accounts/farm-order.utils";
  import { farmSummary } from "../../lib/accounts/farm.utils";
  import { PLATFORM_FARM_ROWS } from "../../platform/farm";
  import RewardsTab from "./rewards/RewardsTab.svelte";
  import OrderLine from "../ui/OrderLine.svelte";
  import RailColumns from "../ui/RailColumns.svelte";
  import {
    PLATFORM_ACCOUNT_DROPS_TABS,
    PLATFORM_CAMPAIGN_KINDS,
    PLATFORM_FINISHED_LINK,
    PLATFORM_INVENTORY_ICON,
    PLATFORM_ORDER_COLUMN,
  } from "../../platform/drops-tabs";
  import { CAMPAIGN_PAGE_SIDES } from "../../platform/exclusions";

  type AccountDropsPropsType = { account: AccountSnapshotType };

  let { account }: AccountDropsPropsType = $props();

  // ! Not a tab: it opens the account's settings at their Drops section, and only on a click.
  const SETTINGS = "settings";

  const TABS: string[] = Object.values(AccountDropsTab).flatMap((shared) => [
    shared,
    ...PLATFORM_ACCOUNT_DROPS_TABS.filter((own) => own.after === shared).map((own) => own.value),
  ]);
  const TAB_PARAM: TabGroupType<string> = {
    param: RouteParam.TAB,
    slugs: Object.fromEntries(TABS.map((value) => [value, value])),
  };

  // ! A campaign no platform kind takes is a Drops one; each is one or the other.
  const DROPS_KIND = "drops";
  const KINDS: string[] = [DROPS_KIND, ...PLATFORM_CAMPAIGN_KINDS.map((kind) => kind.value)];
  const KIND_PARAM: TabGroupType<string> = {
    param: RouteParam.KIND,
    slugs: Object.fromEntries(KINDS.map((value) => [value, value])),
  };

  const hasOthers = $derived((app.snapshot?.accounts.length ?? 0) > 1);
  const tab = $derived(openTab(TAB_PARAM, TABS, AccountDropsTab.ORDER));
  const platformTab = $derived(PLATFORM_ACCOUNT_DROPS_TABS.find((own) => own.value === tab));
  const kind = $derived(openTab(KIND_PARAM, KINDS, DROPS_KIND));
  const platformKind = $derived(PLATFORM_CAMPAIGN_KINDS.find((own) => own.value === kind));
  const ofKind = $derived(
    campaignsOf(account).filter((campaign) =>
      platformKind
        ? platformKind.matches(campaign)
        : !PLATFORM_CAMPAIGN_KINDS.some((own) => own.matches(campaign)),
    ),
  );

  // ! Each kind's own count, like every other tab row: how many of the account's campaigns are
  // Drops (none of the platform kinds) or that platform kind, whatever the group filter shows.
  const kindCounts = $derived.by((): Record<string, number> => {
    const campaigns = campaignsOf(account);

    return {
      [DROPS_KIND]: campaigns.filter(
        (campaign) => !PLATFORM_CAMPAIGN_KINDS.some((own) => own.matches(campaign)),
      ).length,
      ...Object.fromEntries(
        PLATFORM_CAMPAIGN_KINDS.map((own) => [own.value, campaigns.filter(own.matches).length]),
      ),
    };
  });
  const groups = $derived(accountCampaigns(account, ofKind));
  const group = $derived(openTab(CAMPAIGN_GROUP_PARAM, CAMPAIGN_GROUPS, CampaignGroup.TO_MINE));

  const query = $derived(openSearch());
  const hidden = $derived.by(() => {
    const shown = openFilter(CAMPAIGN_FACET_FILTER, FACET_KEYS);

    return FACET_KEYS.filter((key) => !shown.includes(key));
  });

  const alert = $derived(accountAlert(account));
  const shownGroups = $derived(visibleGroups(groups, query, hidden));
  let copying = $state(false);

  // ! A finished campaign has no group of its own (`accountCampaigns`): this line always points
  // to the Inventory, and to the Collection too wherever the platform carries one.
  const openInventoryClaimed = (): void => {
    showTab(TAB_PARAM, AccountDropsTab.INVENTORY);
    showTab(INVENTORY_TAB_PARAM, InventoryTab.CLAIMED);
  };

  const openCampaign = (campaign: CampaignType): void => openCampaignSheet(campaign, account.id);

  // ! `dropsOnly` as `DropsPlatformTabType`'s: the priorities and exclusions stay, an exclusion's
  // channel points side keeping a stream unwatched for points too.
  const sharedLabels: Record<
    AccountDropsTab,
    { label: () => string; icon: IconName; dropsOnly: boolean }
  > = {
    [AccountDropsTab.ORDER]: {
      label: () => t.queue_title(),
      icon: IconName.LIST_ORDERED,
      dropsOnly: true,
    },
    [AccountDropsTab.RULES]: {
      label: () => t.order_tab(),
      icon: IconName.LIST_ORDERED,
      dropsOnly: false,
    },
    [AccountDropsTab.CAMPAIGNS]: {
      label: () => t.drops_tab_campaigns(),
      icon: IconName.GRID,
      dropsOnly: true,
    },
    [AccountDropsTab.INVENTORY]: {
      label: () => t.nav_account_inventory(),
      icon: PLATFORM_INVENTORY_ICON,
      dropsOnly: true,
    },
    [AccountDropsTab.PRIORITIES_EXCLUSIONS]: {
      label: () => t.drops_tab_priorities_exclusions(),
      icon: IconName.EYE_OFF,
      dropsOnly: false,
    },
  };

  const sharedCounts = $derived<Record<AccountDropsTab, number | undefined>>({
    [AccountDropsTab.ORDER]: farmOrder(account).length,
    [AccountDropsTab.RULES]: undefined,
    [AccountDropsTab.CAMPAIGNS]: groupsCount(shownGroups),
    [AccountDropsTab.INVENTORY]: undefined,
    [AccountDropsTab.PRIORITIES_EXCLUSIONS]:
      account.settings.farm.priority_categories.length +
      account.settings.exclusions.ignored.length +
      account.settings.exclusions.categories.length +
      account.settings.exclusions.words.length,
  });

  const isShared = (value: string): value is AccountDropsTab =>
    Object.values<string>(AccountDropsTab).includes(value);

  const dropsOff = $derived(
    !farmsCampaigns(account.settings) &&
      (isShared(tab) ? sharedLabels[tab].dropsOnly : (platformTab?.dropsOnly ?? false)),
  );

  const tabOptions = $derived([
    ...TABS.map((value) => {
      if (isShared(value)) {
        return {
          value,
          label: sharedLabels[value].label(),
          icon: sharedLabels[value].icon,
          count: sharedCounts[value],
        };
      }

      const own = PLATFORM_ACCOUNT_DROPS_TABS.find((item) => item.value === value);

      return {
        value,
        label: own?.label() ?? value,
        icon: own?.icon,
        count: own?.count(account),
      };
    }),
    { value: SETTINGS, label: t.drops_tab_settings(), icon: IconName.SETTINGS },
  ]);

  const choose = (next: string): void => {
    if (next === SETTINGS) {
      openSettingsSection(Page.ACCOUNT_SETTINGS, AccountSettingsSection.DROPS, account.id);
    } else {
      showTab(TAB_PARAM, next);
    }
  };
</script>

{#snippet priorityPanel(fold: PanelFoldType | undefined)}
  <Panel
    {fold}
    count={fold ? account.settings.farm.priority_categories.length : undefined}
    title={t.farm_row_priority_categories()}
    description={t.farm_row_priority_categories_hint()}
  >
    {#snippet actions()}
      <CategoryPicker
        {account}
        description={t.priority_add_text({ account: personMarker(0) })}
        taken={account.settings.farm.priority_categories}
        onpick={(category) =>
          editPriorityCategories(account, [...account.settings.farm.priority_categories, category])}
      />
    {/snippet}
    <PriorityCategories {account} />
  </Panel>
{/snippet}

<PageBody>
  {#if alert}
    <Notice tone={NoticeTone.DANGER} text={alert} />
  {/if}
  <div class="flex flex-wrap items-center justify-between gap-3">
    <Segmented value={tab} label={t.drops_tabs_label()} onchange={choose} options={tabOptions} />
    <TextButton
      label={t.copy_drops_from_account()}
      class="h-auto min-h-8 max-w-full py-1.5 whitespace-normal"
      icon={IconName.COPY}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={false}
      reason={hasOthers ? undefined : t.import_no_account()}
      onclick={() => (copying = true)}
    />
  </div>

  {#if dropsOff}
    {@render dropsOffMessage()}
  {:else if tab === AccountDropsTab.ORDER}
    <OrderLine
      title={t.farm_order_title()}
      summary={farmSummary(account, PLATFORM_FARM_ROWS)}
      onopen={() => showTab(TAB_PARAM, AccountDropsTab.RULES)}
    />
    <RailColumns rail={PLATFORM_ORDER_COLUMN?.shown(account) ? platformColumn : undefined}>
      {#snippet main()}
        <div class="min-w-0" data-queue-column>
          <DropsOrderTab {account} onopen={openCampaign} />
        </div>
      {/snippet}
    </RailColumns>
  {:else if tab === AccountDropsTab.RULES}
    <div class="max-w-4xl" data-farm-column>
      <FarmPriorityList {account} />
    </div>
  {:else if tab === AccountDropsTab.CAMPAIGNS}
    <div class="flex flex-wrap items-center gap-3" data-campaign-kinds>
      {#if PLATFORM_CAMPAIGN_KINDS.length > 0}
        <Segmented
          value={kind}
          label={t.nav_kind_label()}
          onchange={(next) => showTab(KIND_PARAM, next)}
          options={[
            {
              value: DROPS_KIND,
              label: t.nav_kind_drops(),
              icon: IconName.GIFT,
              count: kindCounts[DROPS_KIND],
            },
            ...PLATFORM_CAMPAIGN_KINDS.map((own) => ({
              value: own.value,
              label: own.label(),
              icon: own.icon,
              count: kindCounts[own.value],
            })),
          ]}
        />
      {/if}
      <Segmented
        value={group}
        label={t.rewards_groups_label()}
        onchange={(next) => showTab(CAMPAIGN_GROUP_PARAM, next)}
        options={groupOptions(shownGroups)}
      />
    </div>
    <div class="flex flex-wrap items-center gap-x-3 gap-y-2" data-finished-campaigns>
      <p class="text-sm text-muted-foreground">{t.rewards_finished_hint()}</p>
      <TextButton
        label={t.nav_account_inventory()}
        icon={PLATFORM_INVENTORY_ICON}
        variant={ButtonVariant.OUTLINE}
        size={ButtonSize.SM}
        type={ButtonType.BUTTON}
        disabled={false}
        onclick={openInventoryClaimed}
      />
      {#if PLATFORM_FINISHED_LINK}
        {@const finishedLink = PLATFORM_FINISHED_LINK}
        <TextButton
          label={finishedLink.label()}
          icon={finishedLink.icon}
          variant={ButtonVariant.OUTLINE}
          size={ButtonSize.SM}
          type={ButtonType.BUTTON}
          disabled={false}
          onclick={() => showTab(TAB_PARAM, finishedLink.value)}
        />
      {/if}
    </div>
    <RewardsTab
      {account}
      {group}
      entries={groups[group]}
      icon={platformKind?.icon ?? IconName.GIFT}
      {query}
      {hidden}
      onopen={openCampaign}
    />
  {:else if tab === AccountDropsTab.INVENTORY}
    <AccountInventory {account} />
  {:else if tab === AccountDropsTab.PRIORITIES_EXCLUSIONS}
    <div data-priorities-exclusions>
      <ExclusionModules
        {account}
        focus={CAMPAIGN_PAGE_SIDES}
        before={[
          {
            key: "priority",
            wide: false,
            folds: { holds: "[data-priority-categories]" },
            panel: priorityPanel,
          },
        ]}
      />
    </div>
  {:else if platformTab}
    {@const PlatformTab = platformTab.component}
    <PlatformTab {account} />
  {/if}
  <AccountSaveBar {account} page={Page.ACCOUNT_DROPS} />
</PageBody>

{#snippet platformColumn()}
  {#if PLATFORM_ORDER_COLUMN}<PLATFORM_ORDER_COLUMN.component {account} />{/if}
{/snippet}

{#snippet dropsOffMessage()}
  <FeatureOff
    icon={PAGE_ICONS[Page.ACCOUNT_DROPS]}
    title={t.drops_off_title()}
    text={PLATFORM_PLACES.farmOff()}
    action={t.farm_off_action()}
    onaction={() => openCampaignMasters(account.id)}
  />
{/snippet}

<CopyFromDialog open={copying} {account} onclose={() => (copying = false)} />
