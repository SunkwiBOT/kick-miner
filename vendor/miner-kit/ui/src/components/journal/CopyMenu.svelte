<script lang="ts">
  import { Button } from "$lib/components/ui/button";
  import { Command, CommandItem, CommandList } from "$lib/components/ui/command";
  import { Popover, PopoverContent, PopoverTrigger } from "$lib/components/ui/popover";
  import { cn } from "$lib/utils";
  import { copyText } from "../../lib/clipboard.utils";
  import { describeError } from "../../lib/errors/errors.utils";
  import { number } from "../../lib/format.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import type { JournalEntryType } from "../../lib/journal/journal.utils";
  import { overlay } from "../../lib/state/overlay.svelte";
  import { ToastKind } from "../../lib/state/state.constants";
  import { toast } from "../../lib/state/toasts";
  import { strong } from "../../lib/text.utils";
  import { formatShortDateTime } from "../../lib/time/time.utils";
  import { BadgeMeaning } from "../../lib/badge-meanings.constants";
  import Badge from "../ui/Badge.svelte";
  import Icon from "../ui/Icon.svelte";
  import RichText from "../ui/RichText.svelte";
  import Spinner from "../ui/Spinner.svelte";
  import {
    BUTTON_ICON_SIZES,
    BUTTON_SIZES,
    BUTTON_VARIANTS,
    ButtonSize,
    ButtonType,
    ButtonVariant,
  } from "../ui/button.constants";
  import {
    MENU_DESCRIBED_WIDTH_CLASSES,
    MENU_EDGE_GAP,
    MENU_ITEM_CLASSES,
  } from "../ui/menu.constants";
  import { COPIED_FEEDBACK_MS } from "../ui/ui.constants";

  type CopyMenuPropsType = {
    label: () => string;
    // ! What the list shows, its filters applied.
    shown: JournalEntryType[];
    // ! Everything the tab's view still keeps, whatever its filters, read when the menu opens.
    all: () => Promise<JournalEntryType[]>;
    allLabel: () => string;
    report: (entries: JournalEntryType[]) => string;
  };

  let { label, shown, all, allLabel, report }: CopyMenuPropsType = $props();

  let open = $state(false);
  let copied = $state(false);
  let everything = $state<JournalEntryType[] | null>(null);
  let problem = $state<string | null>(null);

  const iconSize = BUTTON_ICON_SIZES[ButtonSize.MD];

  // ! Read again at each opening: the logs move on while the page stays open.
  $effect(() => {
    if (!open) {
      return;
    }

    everything = null;
    problem = null;
    all().then(
      (entries) => (everything = entries),
      (e: unknown) => (problem = describeError(e)),
    );
  });

  const copy = async (entries: JournalEntryType[]): Promise<void> => {
    open = false;

    if (await copyText(report(entries))) {
      copied = true;
      setTimeout(() => (copied = false), COPIED_FEEDBACK_MS);
    } else {
      toast(ToastKind.ERROR, t.action_failed());
    }
  };
</script>

{#snippet entry(label: string, entries: JournalEntryType[] | null)}
  <span class="flex min-w-0 flex-1 flex-col gap-0.5">
    <span class="flex items-center gap-2">
      <span>{label}</span>
      {#if entries}<Badge text={strong(number(entries.length))} meaning={BadgeMeaning.COUNT} />{/if}
    </span>
    <span class="text-xs leading-snug font-normal text-muted-foreground">
      {#if entries === null}
        {problem ?? t.journal_copy_counting()}
      {:else if entries.length}
        <RichText
          text={t.journal_copy_since({ date: strong(formatShortDateTime(entries.at(-1)!.at)) })}
        />
      {:else}
        {t.journal_copy_none()}
      {/if}
    </span>
  </span>
{/snippet}

<Popover bind:open>
  <PopoverTrigger>
    {#snippet child({ props })}
      <Button
        {...props}
        variant={BUTTON_VARIANTS[ButtonVariant.DEFAULT]}
        size={BUTTON_SIZES[ButtonSize.MD]}
        type={ButtonType.BUTTON}
        aria-expanded={open}
      >
        <span class={cn("inline-flex", copied && "text-success-emphasis")}>
          <Icon name={copied ? IconName.CHECK : IconName.COPY} size={iconSize} />
        </span>
        <span>{copied ? t.common_copied() : label()}</span>
        <Icon name={IconName.DOWN} size={iconSize} class="opacity-50" />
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
        <CommandItem
          value="filtered"
          class={MENU_ITEM_CLASSES}
          disabled={shown.length === 0}
          onSelect={() => copy(shown)}
        >
          <Icon name={IconName.FILTER} size={16} />
          {@render entry(t.journal_copy_filtered(), shown)}
        </CommandItem>
        <CommandItem
          value="all"
          class={MENU_ITEM_CLASSES}
          disabled={!everything?.length}
          onSelect={() => everything && copy(everything)}
        >
          {#if everything === null && !problem}
            <Spinner size={16} />
          {:else}
            <Icon name={IconName.COPY} size={16} />
          {/if}
          {@render entry(allLabel(), everything)}
        </CommandItem>
      </CommandList>
    </Command>
  </PopoverContent>
</Popover>

<span class="sr-only" aria-live="polite">{copied ? t.common_copied() : ""}</span>
