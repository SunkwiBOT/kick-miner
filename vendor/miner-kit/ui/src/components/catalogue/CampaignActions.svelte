<script lang="ts">
  import { Button } from "$lib/components/ui/button";
  import { cn } from "$lib/utils";
  import { warnPinnedUnlinked } from "../../lib/accounts/drops-edits.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { accountOptions } from "../../lib/accounts/account-filter.utils";
  import {
    prioritizeIn,
    setCampaignIgnoredIn,
    setCampaignPinnedIn,
  } from "../../lib/accounts/changes.utils";
  import { ignoredCampaignIds } from "../../lib/accounts/exclusions.utils";
  import {
    campaignGameOf,
    excludeGamesIn,
    gameExcludedIn,
  } from "../../lib/accounts/game-exclusion.utils";
  import type { AccountSettingsType } from "../../lib/bindings/AccountSettingsType";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import { app } from "../../lib/state/app.svelte";
  import {
    campaignChange,
    type CampaignChangeKind,
    changeAccounts,
    gamesChange,
  } from "../../lib/state/bulk.svelte";
  import { campaignOf, knownCampaign } from "../../lib/catalogue/catalogue.svelte";
  import { ChangeKind } from "../../lib/state/state.constants";
  import { strong } from "../../lib/text.utils";
  import ActionButton from "../ui/ActionButton.svelte";
  import ButtonFaces from "../ui/ButtonFaces.svelte";
  import MultiSelect from "../ui/MultiSelect.svelte";
  import {
    BUTTON_ICON_SIZES,
    BUTTON_SIZES,
    BUTTON_VARIANT_CLASSES,
    BUTTON_VARIANTS,
    ButtonSize,
    ButtonType,
    ButtonVariant,
  } from "../ui/button.constants";
  import { MenuAlign } from "../ui/menu.constants";
  import IgnoreMenu from "./IgnoreMenu.svelte";
  import { CampaignAction } from "./catalogue.constants";
  import { busyLabel } from "./catalogue.utils";

  type CampaignActionsPropsType = {
    campaignId: string | null;
    name: string;
    selected: string[];
    minable: boolean;
    busy: CampaignAction | null;
    onselect: (ids: string[]) => void;
  };

  let {
    campaignId,
    name,
    selected,
    minable,
    busy = $bindable(),
    onselect,
  }: CampaignActionsPropsType = $props();

  const iconSize = BUTTON_ICON_SIZES[ButtonSize.MD];

  const accounts = $derived(app.snapshot?.accounts ?? []);
  const chosen = $derived(accounts.filter((a) => selected.includes(a.id)));
  const idle = $derived(campaignId === null ? t.badge_no_running_campaign() : undefined);
  const unminable = $derived(idle ?? (minable ? undefined : t.campaign_nothing_to_mine()));
  const known = $derived(campaignId === null ? undefined : knownCampaign(accounts, campaignId));
  const game = $derived(known ? campaignGameOf(known) : null);

  const allOf = (ids: (account: AccountSnapshotType) => string[]): boolean =>
    campaignId !== null &&
    chosen.length > 0 &&
    chosen.every((account) => ids(account).includes(campaignId));

  const allIgnore = $derived(allOf((a) => ignoredCampaignIds(a.settings.exclusions)));
  const allSelected = $derived(allOf((a) => a.settings.farm.pinned_campaign_ids));
  // ! The accounts' settings change before the request ends: until then each button keeps the
  // action clicked, never the one its new state offers next.
  const restores = $derived(
    busy === CampaignAction.RESTORE ||
      (busy !== CampaignAction.IGNORE && busy !== CampaignAction.EXCLUDE_GAME && allIgnore),
  );
  const unpins = $derived(
    busy === CampaignAction.UNSELECT || (busy !== CampaignAction.SELECT && allSelected),
  );
  const gameExcluded = $derived(
    game !== null &&
      chosen.length > 0 &&
      chosen.every((account) => gameExcludedIn(account.settings, game.game)),
  );
  const ignoring = $derived(
    busy === CampaignAction.IGNORE ||
      busy === CampaignAction.RESTORE ||
      busy === CampaignAction.EXCLUDE_GAME,
  );

  const act = async (
    key: CampaignAction,
    kind: CampaignChangeKind,
    change: (settings: AccountSettingsType, id: string) => void,
  ): Promise<void> => {
    if (campaignId === null) {
      return;
    }

    const id = campaignId;

    const campaign = chosen.map((account) => campaignOf(account, id)).find(Boolean);

    busy = key;
    await changeAccounts(selected, campaignChange(kind, name, campaign), (settings) =>
      change(settings, id),
    );
    busy = null;

    if (kind === ChangeKind.SELECTED) {
      warnPinnedUnlinked(campaign);
    }
  };

  const ignoreCampaign = (): Promise<void> =>
    act(CampaignAction.IGNORE, ChangeKind.IGNORED, (settings, id) =>
      setCampaignIgnoredIn(settings, id, true),
    );

  const excludeGame = async (): Promise<void> => {
    if (game === null) {
      return;
    }

    const excluded = game;

    busy = CampaignAction.EXCLUDE_GAME;
    await changeAccounts(selected, gamesChange([excluded.game]), (settings) =>
      excludeGamesIn(settings, [excluded]),
    );
    busy = null;
  };
</script>

<div class="w-full sm:mr-auto sm:w-56">
  <MultiSelect
    values={selected}
    options={accountOptions(accounts)}
    label={t.common_account()}
    allLabel={t.common_accounts_all()}
    noneLabel={t.common_accounts_none()}
    countLabel={(count) => t.common_accounts_count({ accountCount: strong(count) })}
    align={MenuAlign.LEFT}
    searchable={true}
    onchange={onselect}
  />
</div>
{#if restores || game === null}
  <ActionButton
    icon={restores ? IconName.EYE : IconName.EYE_OFF}
    label={restores ? t.ignored_restore() : t.campaign_ignore()}
    busyLabel={busy ? busyLabel(busy) : ""}
    busy={ignoring}
    disabled={busy !== null || selected.length === 0}
    reason={idle}
    variant={ButtonVariant.DEFAULT}
    size={ButtonSize.MD}
    type={ButtonType.BUTTON}
    onclick={() =>
      restores
        ? act(CampaignAction.RESTORE, ChangeKind.UNIGNORED, (settings, id) =>
            setCampaignIgnoredIn(settings, id, false),
          )
        : ignoreCampaign()}
  />
{:else}
  <IgnoreMenu
    game={game.game}
    excluded={gameExcluded}
    align={MenuAlign.LEFT}
    onignore={() => void ignoreCampaign()}
    onexclude={() => void excludeGame()}
  >
    {#snippet trigger(props, open)}
      <Button
        {...props}
        variant={BUTTON_VARIANTS[ButtonVariant.DEFAULT]}
        size={BUTTON_SIZES[ButtonSize.MD]}
        class={cn(BUTTON_VARIANT_CLASSES[ButtonVariant.DEFAULT], "min-w-0")}
        type={ButtonType.BUTTON}
        aria-expanded={open}
        aria-busy={ignoring}
        disabled={busy !== null || selected.length === 0}
      >
        <ButtonFaces
          icon={IconName.EYE_OFF}
          size={iconSize}
          label={t.campaign_ignore()}
          busyLabel={busy ? busyLabel(busy) : ""}
          busy={ignoring}
          menu
        />
      </Button>
    {/snippet}
  </IgnoreMenu>
{/if}
<ActionButton
  icon={IconName.PIN}
  label={unpins ? t.pin_unpin() : t.pin_pin()}
  busyLabel={busy ? busyLabel(busy) : ""}
  busy={busy === CampaignAction.SELECT || busy === CampaignAction.UNSELECT}
  disabled={busy !== null || selected.length === 0}
  reason={unminable}
  variant={ButtonVariant.DEFAULT}
  size={ButtonSize.MD}
  type={ButtonType.BUTTON}
  onclick={() =>
    unpins
      ? act(CampaignAction.UNSELECT, ChangeKind.UNSELECTED, (settings, id) =>
          setCampaignPinnedIn(settings, id, false),
        )
      : act(CampaignAction.SELECT, ChangeKind.SELECTED, (settings, id) =>
          setCampaignPinnedIn(settings, id, true),
        )}
/>
<ActionButton
  icon={IconName.ARROW_UP}
  label={t.campaign_prioritize()}
  busyLabel={busy ? busyLabel(busy) : ""}
  busy={busy === CampaignAction.FIRST}
  disabled={busy !== null || selected.length === 0}
  reason={unminable}
  variant={ButtonVariant.PRIMARY}
  size={ButtonSize.MD}
  type={ButtonType.BUTTON}
  onclick={() =>
    act(CampaignAction.FIRST, ChangeKind.PRIORITIZED, (settings, id) => prioritizeIn(settings, id))}
/>
