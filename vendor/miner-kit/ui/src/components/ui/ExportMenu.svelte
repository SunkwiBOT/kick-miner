<script lang="ts">
  import { Button } from "$lib/components/ui/button";
  import { Command, CommandItem, CommandList } from "$lib/components/ui/command";
  import { Popover, PopoverContent, PopoverTrigger } from "$lib/components/ui/popover";
  import { cn } from "$lib/utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { ExportFormat } from "../../lib/bindings/ExportFormat";
  import { overlay } from "../../lib/state/overlay.svelte";
  import Icon from "./Icon.svelte";
  import Spinner from "./Spinner.svelte";
  import {
    BUTTON_ICON_SIZES,
    BUTTON_SIZES,
    BUTTON_VARIANTS,
    ButtonSize,
    ButtonType,
    ButtonVariant,
  } from "./button.constants";
  import { MENU_DESCRIBED_WIDTH_CLASSES, MENU_EDGE_GAP, MENU_ITEM_CLASSES } from "./menu.constants";

  // ! One chevron menu for every export (the Journal's, the predictions'…): CSV and JSON side by
  // side, each with its own one-line hint.
  const ENTRIES = [
    {
      format: ExportFormat.CSV,
      label: () => t.journal_export_csv(),
      hint: () => t.journal_export_csv_hint(),
    },
    {
      format: ExportFormat.JSON,
      label: () => t.journal_export_json(),
      hint: () => t.journal_export_json_hint(),
    },
  ];

  type ExportMenuPropsType = {
    label: () => string;
    busy: boolean;
    onexport: (format: ExportFormat) => void;
  };

  let { label, busy, onexport }: ExportMenuPropsType = $props();

  let open = $state(false);

  const iconSize = BUTTON_ICON_SIZES[ButtonSize.MD];

  const choose = (format: ExportFormat): void => {
    open = false;
    onexport(format);
  };
</script>

<Popover bind:open>
  <PopoverTrigger>
    {#snippet child({ props })}
      <Button
        {...props}
        variant={BUTTON_VARIANTS[ButtonVariant.DEFAULT]}
        size={BUTTON_SIZES[ButtonSize.MD]}
        type={ButtonType.BUTTON}
        aria-expanded={open}
        aria-busy={busy}
        disabled={busy}
        class="min-w-0"
      >
        {#if busy}
          <Spinner size={iconSize} />
        {:else}
          <Icon name={IconName.ARROW_DOWN_TO_LINE} size={iconSize} />
        {/if}
        <span class="truncate">{busy ? t.export_csv_downloading() : label()}</span>
        <Icon name={IconName.DOWN} size={iconSize} class={cn("opacity-50", busy && "hidden")} />
      </Button>
    {/snippet}
  </PopoverTrigger>
  <PopoverContent
    class={MENU_DESCRIBED_WIDTH_CLASSES}
    align="end"
    collisionPadding={{
      top: MENU_EDGE_GAP,
      right: MENU_EDGE_GAP,
      left: MENU_EDGE_GAP,
      bottom: overlay.bottom + MENU_EDGE_GAP,
    }}
  >
    <Command label={label()}>
      <CommandList class="p-1" aria-label={label()}>
        {#each ENTRIES as entry (entry.format)}
          <CommandItem
            value={entry.format}
            class={MENU_ITEM_CLASSES}
            onSelect={() => choose(entry.format)}
          >
            <Icon name={IconName.FILE} size={16} />
            <span class="flex min-w-0 flex-1 flex-col gap-0.5">
              <span>{entry.label()}</span>
              <span class="text-xs leading-snug font-normal text-muted-foreground">
                {entry.hint()}
              </span>
            </span>
          </CommandItem>
        {/each}
      </CommandList>
    </Command>
  </PopoverContent>
</Popover>
