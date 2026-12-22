<script lang="ts" generics="T">
  import { untrack, type Snippet } from "svelte";
  import type { Attachment } from "svelte/attachments";

  import { badgeVariants } from "$lib/components/ui/badge";
  import { Popover, PopoverContent, PopoverTrigger } from "$lib/components/ui/popover";
  import { cn } from "$lib/utils";
  import { number } from "../../lib/format.utils";
  import { strong } from "../../lib/text.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { overlay } from "../../lib/state/overlay.svelte";
  import { BadgeMeaning } from "../../lib/badge-meanings.constants";
  import { IconName } from "../../lib/icons.constants";
  import { matchesSearch, normalizeSearch } from "../../lib/search/search.utils";
  import Badge from "./Badge.svelte";
  import Icon from "./Icon.svelte";
  import NameList from "./NameList.svelte";
  import RichText from "./RichText.svelte";
  import SearchField from "./SearchField.svelte";
  import { BADGE_CHIP_CLASSES, BADGE_KIND_VARIANTS, BadgeKind } from "./badge.constants";
  import { KeyboardKey } from "./field.constants";
  import { NameListKind, ROW_LINK_SELECTOR } from "./link.constants";
  import { MENU_EDGE_GAP } from "./menu.constants";
  import { edgeFade, overscrollWhenScrollable } from "./edge-fade.utils";
  import { ROW_LINK_HOVER_CLASSES, ROW_SURFACE_CLASSES } from "./ui.constants";

  // ! The names past `shown` open in a searchable list whose rows are the entities themselves
  // (their own links), never options to pick: the arrow keys move between them, Enter follows the
  // focused link like anywhere else.
  type OverflowNamesPropsType = {
    items: T[];
    shown: number;
    title: string;
    key: (item: T) => string;
    words: (item: T) => string[];
    item: Snippet<[T]>;
    class?: string;
    itemClass?: string;
    onshow?: (items: T[]) => void;
  };

  let {
    items,
    shown,
    title,
    key,
    words,
    item,
    class: className,
    itemClass,
    onshow,
  }: OverflowNamesPropsType = $props();

  const uid = $props.id();
  const listId = `${uid}-list`;

  let open = $state(false);
  let query = $state("");
  let search = $state<HTMLElement | null>(null);
  let list = $state<HTMLUListElement | null>(null);

  const visible = $derived(items.slice(0, shown));
  const hidden = $derived(items.length - visible.length);
  const needle = $derived(normalizeSearch(query));
  const matching = $derived(
    needle
      ? items.filter((entry) => words(entry).some((word) => matchesSearch(word, needle)))
      : items,
  );

  // ! Callers read names (pictures, lookups) only for what is on screen: the first ones, then every one once opened.
  $effect(() => {
    const names = visible;

    untrack(() => onshow?.(names));
  });

  const toggled = (next: boolean): void => {
    if (next) {
      onshow?.(items);
    } else {
      query = "";
    }
  };

  // ! Each row's own control (its link, not its picture's twin), in the list's order.
  const rowTargets = (): HTMLElement[] =>
    [...(list?.children ?? [])].flatMap((row) => {
      const target = row.querySelector<HTMLElement>(ROW_LINK_SELECTOR);

      return target ? [target] : [];
    });

  const STEPS: Partial<Record<string, number>> = {
    [KeyboardKey.ARROW_DOWN]: 1,
    [KeyboardKey.ARROW_UP]: -1,
  };

  // ! `from`: the focused row's index, -1 from the search field.
  const step = (event: KeyboardEvent, from: number): void => {
    const targets = rowTargets();
    const by = STEPS[event.key];

    if (by === undefined || targets.length === 0) {
      return;
    }

    event.preventDefault();

    if (from + by < 0) {
      search?.querySelector("input")?.focus();
    } else {
      targets[Math.min(from + by, targets.length - 1)]?.focus();
    }
  };

  const arrowKeys: Attachment<HTMLElement> = (node) => {
    const onkeydown = (event: KeyboardEvent): void =>
      step(
        event,
        rowTargets().findIndex((target) => target === document.activeElement),
      );

    node.addEventListener("keydown", onkeydown);

    return () => node.removeEventListener("keydown", onkeydown);
  };
</script>

<NameList kind={NameListKind.WRAP} class={className}>
  {#each visible as entry (key(entry))}<li class={itemClass}>{@render item(entry)}</li>{/each}
  {#if hidden > 0}<li class={itemClass}>
      <Popover bind:open onOpenChange={toggled}>
        <PopoverTrigger>
          {#snippet child({ props })}
            <button
              {...props}
              type="button"
              class={cn(
                badgeVariants({ variant: BADGE_KIND_VARIANTS[BadgeKind.CHIP] }),
                BADGE_CHIP_CLASSES,
                "cursor-pointer font-semibold tabular-nums hover:bg-foreground/15",
              )}
            >
              +{number(hidden)}<span class="sr-only">
                {t.name_list_show_all({ listTitle: title, nameCount: number(items.length) })}
              </span><Icon name={IconName.DOWN} size={12} />
            </button>
          {/snippet}
        </PopoverTrigger>
        <PopoverContent
          class="w-80 gap-2"
          align="start"
          data-overflow-names-popover
          aria-label={title}
          collisionPadding={{
            top: MENU_EDGE_GAP,
            right: MENU_EDGE_GAP,
            left: MENU_EDGE_GAP,
            bottom: overlay.bottom + MENU_EDGE_GAP,
          }}
        >
          <p class="flex items-center gap-2 text-xs font-semibold text-muted-foreground">
            {title}<Badge text={strong(number(items.length))} meaning={BadgeMeaning.COUNT} />
          </p>
          <div bind:this={search}>
            <SearchField
              placeholder={t.common_search()}
              aria-label={t.common_search()}
              aria-controls={matching.length > 0 ? listId : undefined}
              bind:value={query}
              busy={false}
              onkeydown={(event) => step(event, -1)}
            />
          </div>
          {#if matching.length === 0}
            <p class="px-2 py-1.5 text-hint text-muted-foreground">
              <RichText text={t.search_no_result({ query: strong(query.trim()) })} />
            </p>
          {:else}
            <ul
              id={listId}
              bind:this={list}
              class="m-0 flex max-h-72 min-h-0 list-none flex-col overflow-x-hidden overflow-y-auto p-0.5 text-hint"
              aria-label={title}
              {@attach arrowKeys}
              {@attach edgeFade}
              {@attach overscrollWhenScrollable}
            >
              <!-- ! Rows of links, not a menu's options: each as tall as the name it holds, its link
              clickable across the whole row; a row holding no link never lights up. -->
              {#each matching as entry (key(entry))}<li
                  class={cn(
                    "flex min-w-0 items-center px-2 py-1",
                    itemClass,
                    ROW_SURFACE_CLASSES,
                    ROW_LINK_HOVER_CLASSES,
                    "rounded-md",
                  )}
                  data-row-link
                >
                  {@render item(entry)}
                </li>{/each}
            </ul>
          {/if}
        </PopoverContent>
      </Popover>
    </li>{/if}
</NameList>
