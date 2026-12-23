<script lang="ts">
  import { accountName } from "../../lib/accounts/account-name";
  import { Button } from "$lib/components/ui/button";
  import { Command, CommandItem, CommandList, CommandSeparator } from "$lib/components/ui/command";
  import { Popover, PopoverContent, PopoverTrigger } from "$lib/components/ui/popover";
  import { cn } from "$lib/utils";
  import { saveAccountSettingsFile } from "../../lib/api/client";
  import { isTauri } from "../../lib/api/tauri";
  import { ImportSource } from "../../lib/accounts/accounts.constants";
  import { settingsFile, settingsFileName } from "../../lib/accounts/settings-file";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import { describeError } from "../../lib/errors/errors.utils";
  import { peopleMarkers } from "../../lib/format.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { app } from "../../lib/state/app.svelte";
  import { overlay } from "../../lib/state/overlay.svelte";
  import { ToastKind } from "../../lib/state/state.constants";
  import { toast } from "../../lib/state/toasts";
  import { code } from "../../lib/text.utils";
  import ImportDialog from "../account/points/ImportDialog.svelte";
  import Icon from "../ui/Icon.svelte";
  import RichText from "../ui/RichText.svelte";
  import {
    BUTTON_ICON_SIZES,
    BUTTON_SIZES,
    BUTTON_VARIANTS,
    ButtonSize,
    ButtonType,
    ButtonVariant,
  } from "../ui/button.constants";
  import { MENU_EDGE_GAP, MENU_ITEM_CLASSES } from "../ui/menu.constants";
  import { BulkDialog } from "../pages/home.constants";
  import ApplySettingsDialog from "./ApplySettingsDialog.svelte";
  import RemoveAccountsDialog from "./RemoveAccountsDialog.svelte";
  import SettingsImportDialog from "./SettingsImportDialog.svelte";
  import SyncDialog from "./SyncDialog.svelte";

  // ! Every action on the chosen accounts past pausing them, each opening its own dialog.
  type BulkMenuPropsType = {
    accounts: AccountSnapshotType[];
    disabled: boolean;
    onremoved: () => void;
  };

  let { accounts, disabled, onremoved }: BulkMenuPropsType = $props();

  let open = $state(false);
  let dialog = $state<BulkDialog | null>(null);
  // ! The accounts a dialog acts on, kept from its opening: the selection may change behind it.
  let targetIds = $state<string[]>([]);
  const targets = $derived((app.snapshot?.accounts ?? []).filter((a) => targetIds.includes(a.id)));

  const size = ButtonSize.MD;
  const iconSize = BUTTON_ICON_SIZES[size];

  const show = (next: BulkDialog): void => {
    open = false;
    targetIds = accounts.map((a) => a.id);
    dialog = next;
  };

  const exportSettings = async (): Promise<void> => {
    open = false;

    const now = new Date();
    const name = settingsFileName(now);
    const chosen = accounts;

    try {
      const path = await saveAccountSettingsFile(
        JSON.stringify(settingsFile(chosen, now), null, 2),
        name,
      );

      if (path) {
        toast(ToastKind.SUCCESS, t.home_export_title(), {
          description: t.export_saved_to({ path: code(path) }),
        });
      } else if (!isTauri()) {
        toast(ToastKind.SUCCESS, t.home_export_title(), {
          description: t.home_export_detail({
            account: peopleMarkers(0, chosen.length),
            file: code(name),
          }),
          people: chosen.map((a) => ({
            name: accountName(a),
            avatar: a.avatar_url,
            channel: null,
          })),
        });
      }
    } catch (e: unknown) {
      toast(ToastKind.ERROR, t.action_failed(), { description: describeError(e) });
    }
  };
</script>

<Popover bind:open>
  <PopoverTrigger>
    {#snippet child({ props })}
      <Button
        {...props}
        variant={BUTTON_VARIANTS[ButtonVariant.OUTLINE]}
        size={BUTTON_SIZES[size]}
        type={ButtonType.BUTTON}
        aria-expanded={open}
        {disabled}
        class="min-w-0"
      >
        <Icon name={IconName.ELLIPSIS} size={iconSize} />
        <span class="truncate">{t.home_more_actions()}</span>
        <Icon name={IconName.DOWN} size={iconSize} class="opacity-50" />
      </Button>
    {/snippet}
  </PopoverTrigger>
  <PopoverContent
    class="w-80 p-1"
    align="end"
    collisionPadding={{
      top: MENU_EDGE_GAP,
      right: MENU_EDGE_GAP,
      left: MENU_EDGE_GAP,
      bottom: overlay.bottom + MENU_EDGE_GAP,
    }}
  >
    <Command label={t.home_more_actions()}>
      <CommandList class="p-1" aria-label={t.home_more_actions()}>
        <CommandItem value="sync" class={MENU_ITEM_CLASSES} onSelect={() => show(BulkDialog.SYNC)}>
          <RichText text={t.home_bulk_sync()} control={true} />
        </CommandItem>
        <CommandItem
          value="apply"
          class={MENU_ITEM_CLASSES}
          onSelect={() => show(BulkDialog.APPLY)}
        >
          {t.home_bulk_apply_settings()}
        </CommandItem>
        <CommandItem
          value="channels"
          class={MENU_ITEM_CLASSES}
          onSelect={() => show(BulkDialog.CHANNELS)}
        >
          {t.home_bulk_add_channels()}
        </CommandItem>
        <CommandSeparator class="my-1" />
        <CommandItem
          value="export"
          class={MENU_ITEM_CLASSES}
          onSelect={() => void exportSettings()}
        >
          {t.home_bulk_export()}
        </CommandItem>
        <CommandItem
          value="import"
          class={MENU_ITEM_CLASSES}
          onSelect={() => show(BulkDialog.IMPORT)}
        >
          {t.home_bulk_import()}
        </CommandItem>
        <CommandSeparator class="my-1" />
        <CommandItem
          value="remove"
          class={cn(MENU_ITEM_CLASSES, "text-destructive data-selected:text-destructive")}
          onSelect={() => show(BulkDialog.REMOVE)}
        >
          {t.home_bulk_remove()}
        </CommandItem>
      </CommandList>
    </Command>
  </PopoverContent>
</Popover>

{#if targets.length > 0}
  <SyncDialog
    open={dialog === BulkDialog.SYNC}
    accounts={targets}
    onclose={() => (dialog = null)}
  />
  <ApplySettingsDialog
    open={dialog === BulkDialog.APPLY}
    accounts={targets}
    onclose={() => (dialog = null)}
  />
  <ImportDialog
    open={dialog === BulkDialog.CHANNELS}
    accounts={targets}
    start={ImportSource.SEARCH}
    onclose={() => (dialog = null)}
  />
  <SettingsImportDialog
    open={dialog === BulkDialog.IMPORT}
    accounts={targets}
    onclose={() => (dialog = null)}
  />
  <RemoveAccountsDialog
    open={dialog === BulkDialog.REMOVE}
    accounts={targets}
    onclose={() => (dialog = null)}
    {onremoved}
  />
{/if}
