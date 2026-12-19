<script lang="ts">
  import { Card } from "$lib/components/ui/card";
  import { Checkbox } from "$lib/components/ui/checkbox";
  import { PauseScope } from "../../lib/accounts/account-state.constants";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import { number } from "../../lib/format.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { holdBottom } from "../../lib/state/overlay.svelte";
  import { homeSelection, setHomeSelected } from "../../lib/state/home-selection.svelte";
  import { strong } from "../../lib/text.utils";
  import PauseControl from "../ui/PauseControl.svelte";
  import RichText from "../ui/RichText.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { MenuAlign } from "../ui/menu.constants";
  import BulkMenu from "./BulkMenu.svelte";

  // ! The « select / edit » mode's own bar, pinned to the page's bottom: what is ticked, the actions
  // on it, « Cancel » (puts the accounts back in the order they had when the mode began) and
  // « Done ».
  type SelectionBarPropsType = {
    accounts: AccountSnapshotType[];
    oncancel: () => void;
    ondone: () => void;
  };

  let { accounts, oncancel, ondone }: SelectionBarPropsType = $props();

  let bar = $state<HTMLElement | null>(null);

  $effect(() => (bar ? holdBottom(bar) : undefined));

  const chosen = $derived(accounts.filter((a) => homeSelection.ids.includes(a.id)));
  const all = $derived(chosen.length === accounts.length);
  const none = $derived(chosen.length === 0);
</script>

<Card
  bind:ref={bar}
  class="sticky bottom-0 z-10 mt-auto flex-row flex-wrap items-center gap-2 px-4 py-3 shadow-lg ring-2 ring-primary"
  role="toolbar"
  aria-label={t.home_selection_actions()}
  data-home-selection-bar
>
  <label class="flex items-center gap-2 pr-1 text-hint font-medium">
    <Checkbox
      checked={all}
      indeterminate={!none && !all}
      aria-label={t.common_select_all()}
      onCheckedChange={() => setHomeSelected(all ? [] : accounts.map((a) => a.id))}
    />
    <span class="whitespace-nowrap tabular-nums">
      {#if none}
        {t.home_selected_none()}
      {:else}
        <RichText
          text={t.home_selected_count({
            count: chosen.length,
            formattedCount: strong(number(chosen.length)),
          })}
        />
      {/if}
    </span>
  </label>
  <span class="mx-1 h-6 w-px bg-border max-sm:hidden" aria-hidden="true"></span>
  <PauseControl
    accounts={chosen}
    scope={PauseScope.ACCOUNT}
    align={MenuAlign.LEFT}
    disabled={none}
  />
  <BulkMenu accounts={chosen} disabled={none} onremoved={() => setHomeSelected([])} />
  <div class="ml-auto flex gap-2">
    <TextButton
      label={t.common_cancel()}
      icon={IconName.X}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={false}
      onclick={oncancel}
    />
    <TextButton
      label={t.home_selection_done()}
      icon={IconName.CHECK}
      variant={ButtonVariant.PRIMARY}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={false}
      onclick={ondone}
    />
  </div>
</Card>
