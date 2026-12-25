<script lang="ts" module>
  import type { Snippet } from "svelte";

  // ! Only some of the list's items, found by a search: each keeps its place among them all, and
  // none moves, `reason` telling why on its grip. `empty`: what stands for no result.
  export type SortableFilterType<T> = {
    placeOf: (item: T) => number;
    total: number;
    reason: string;
    empty: Snippet;
  };
</script>

<script lang="ts" generics="T">
  import { untrack } from "svelte";

  import { cn } from "$lib/utils";
  import type { TextLinkType } from "../../lib/text.utils";
  import EmptyState from "./EmptyState.svelte";
  import GripArrows from "./GripArrows.svelte";
  import Icon from "./Icon.svelte";
  import Tip from "./Tip.svelte";
  import { edgeFade } from "./edge-fade.utils";
  import { stackedControls } from "./stacked-controls.utils";
  import { ListWindow } from "./list-window.svelte";
  import SortableNumbers from "./SortableNumbers.svelte";
  import { Sortable } from "./sortable.svelte";
  import { RAISED_CLASSES, ROW_SURFACE_CLASSES } from "./ui.constants";
  import { ListSize } from "./virtual-list.constants";
  import { number } from "../../lib/format.utils";
  import { IconName } from "../../lib/icons.constants";

  // ! A row before it is measured: its grip between its two arrows.
  const ROW_ESTIMATE_PX = 84;

  type SortableListPropsType = {
    items: T[];
    key: (item: T) => string;
    name: (item: T) => string;
    onreorder: (items: T[], moved: T) => void;
    row: Snippet<[T, number]>;
    background?: Snippet<[T]>;
    lead?: Snippet<[T]>;
    // ! What a row is, as an icon on its tile, `muted` with a row that takes nothing: beside its
    // grip, or above its arrows on a phone, where its text needs the width.
    icon?: (item: T) => { name: IconName; muted: boolean };
    header?: Snippet;
    actions?: Snippet<[T, number]>;
    empty: string;
    emptyLinks?: TextLinkType[];
    upLabel: string;
    downLabel: string;
    // ! A row the list holds but the user does not move (one a linked library adds): no grip, no
    // arrows, and no other row moves past it.
    pinned?: (item: T) => boolean;
    // ! The lines of the list that hold no place in its order: the rows move past them, and none of
    // them moves. The `whole` ones are drawn by `line` alone, edge to edge; the others as any row,
    // without a grip.
    aside?: {
      holds: (item: T) => boolean;
      whole: (item: T) => boolean;
      line: Snippet<[T]>;
    };
    // ! What shows above the rows it holds, by their place in the list, with no effect on how they
    // move.
    note?: { holds: (item: T, place: number) => boolean; label: Snippet<[T]> };
    // ! `ListSize.WHOLE` for the only module of its page, with nothing below it, or inside a window,
    // whose content scrolls as one.
    size?: ListSize;
    // ! Each row shows its place in the list, where the place itself matters (a limit counted in the
    // list's order); the number mode's own places stand in for it while it is on.
    ranked?: boolean;
    filter?: SortableFilterType<T> | null;
    // ! A row's controls stay side by side, however tall the row.
    actionsInLine?: boolean;
  };

  let {
    items,
    key,
    name,
    onreorder,
    row,
    background,
    lead,
    icon,
    header,
    actions,
    empty,
    emptyLinks,
    upLabel,
    downLabel,
    pinned = () => false,
    aside,
    note,
    size = ListSize.BOX,
    ranked = false,
    actionsInLine = false,
    filter = null,
  }: SortableListPropsType = $props();

  const sortable: Sortable<T> = new Sortable<T>({
    items: () => items,
    key: (item) => key(item),
    name: (item) => name(item),
    onreorder: (next, moved) => onreorder(next, moved),
    pinned: (item) => pinned(item),
    aside: (item) => aside?.holds(item) ?? false,
    window: () => list,
  });

  const list: ListWindow = new ListWindow({
    count: () => sortable.entries.length,
    columns: () => 1,
    key: (row) => sortable.keyAt(row),
    find: (wanted) => sortable.lines.indexOf(wanted),
    size: () => size,
    estimate: () => ROW_ESTIMATE_PX,
    gap: () => 0,
  });

  $effect(() => list.hold(sortable.dragging));

  $effect(() => {
    if (filter) {
      untrack(() => sortable.cancel());
    }
  });
</script>

{#if sortable.count() === 0 && !filter}
  <EmptyState text={empty} links={emptyLinks} />
{/if}
{#if items.length > 0 || filter}
  <!-- ! Clipped, not hidden: the number mode's bar stays at the bottom of the screen. -->
  <div class="flex flex-col overflow-clip rounded-lg border">
    {#if header}
      <div
        class="flex min-h-11 flex-wrap items-center gap-x-3 gap-y-2 border-b bg-muted/50 px-3 py-1.5"
      >
        {@render header()}
      </div>
    {/if}
    <!-- ! The box scrolls; the rows' own element inside it keeps the room of the rows not drawn. -->
    <div
      class={cn("flex flex-col [overflow-anchor:none]", size === ListSize.BOX && "overflow-y-auto")}
      style:max-height={list.cap === null ? undefined : `${list.cap}px`}
      {@attach edgeFade}
    >
      <!-- ! `min-height`: rows leaving before the paddings follow would shrink the scroll for one
           layout, and the browser would clamp the scroll position there for good. -->
      <div
        class="flex flex-col"
        role="list"
        data-more-rows={list.span.end < list.rows ? "" : undefined}
        style:padding-top="{list.span.before}px"
        style:padding-bottom="{list.span.after}px"
        style:min-height="{list.span.total}px"
        {@attach list.attach}
        {@attach sortable.zone}
      >
        {#each sortable.drawn as entry (entry.id)}
          {@const item = sortable.itemOf(entry) as T}
          {@const index = sortable.placeOf(entry)}
          {@const place = filter ? filter.placeOf(item) : index}
          {@const placed = !aside?.holds(item)}
          <div
            class={cn(
              "relative isolate shrink-0 overflow-hidden border-b bg-card last:border-b-0",
              sortable.rowClass(entry),
            )}
            role="listitem"
            aria-label={name(item)}
            aria-posinset={placed ? place + 1 : undefined}
            aria-setsize={placed ? (filter ? filter.total : sortable.count()) : undefined}
            data-spotlight-item
            data-picture-ground={background ? "" : undefined}
          >
            {#if background}{@render background(item)}{/if}
            {#if note?.holds(item, place)}
              <div class="border-b border-dashed bg-muted/60 text-hint" data-row-note>
                {@render note.label(item)}
              </div>
            {/if}
            {#if aside?.whole(item)}
              {@render aside.line(item)}
            {:else}
              <!-- ! On a phone the row's buttons take a line of their own, under the content. The
          hover tint sits on this layer, above the row's banner, half see-through so the banner shows. -->
              <div
                class={cn(
                  "flex min-h-13 items-center gap-3 px-3 py-2.5 max-sm:gap-2",
                  ROW_SURFACE_CLASSES,
                  "hover:before:bg-accent/50",
                )}
              >
                {#if ranked}
                  <!-- ! A place is a control, not a value: plain, never bold. -->
                  <span
                    class="min-w-[3ch] shrink-0 text-right text-sm tabular-nums"
                    data-row-rank={place + 1}
                  >
                    {#if !sortable.numbering}{number(place + 1)}{/if}
                  </span>
                {/if}
                {#if lead}{@render lead(item)}{/if}
                <div
                  class="flex shrink-0 items-center gap-3 max-sm:flex-col max-sm:gap-1"
                  data-row-handle
                >
                  {#if icon}
                    {@const own = icon(item)}
                    <span
                      class={cn(
                        "flex size-8 shrink-0 items-center justify-center rounded-md bg-primary/10 text-link sm:order-last",
                        own.muted && "opacity-50",
                      )}
                      data-row-icon
                    >
                      <Icon name={own.name} size={16} />
                    </span>
                  {/if}
                  {#if !placed || pinned(item)}
                    <span class="w-7 shrink-0" aria-hidden="true"></span>
                  {:else if filter}
                    <Tip text={filter.reason}>
                      {#snippet children(props)}
                        <span
                          {...props}
                          class="relative z-10 inline-flex size-7 shrink-0 cursor-help items-center justify-center text-muted-foreground opacity-50"
                          role="img"
                          aria-label={filter.reason}
                          data-grip-locked
                        >
                          <Icon name={IconName.GRIP} size={18} class="[stroke-width:3.25]" />
                        </span>
                      {/snippet}
                    </Tip>
                  {:else}
                    <GripArrows {sortable} {index} id={key(item)} {upLabel} {downLabel} />
                  {/if}
                </div>
                <div
                  class="flex min-w-0 flex-1 items-center gap-3 max-sm:flex-col max-sm:items-stretch max-sm:gap-2"
                >
                  <div class="flex min-w-0 flex-1 items-center gap-3">
                    {@render row(item, index)}
                  </div>
                  {#if actions}<div
                      class={[
                        RAISED_CLASSES,
                        "flex shrink-0 items-center gap-1.5 not-has-[*]:hidden max-sm:justify-end sm:data-stacked:flex-col",
                      ]}
                      {@attach actionsInLine ? undefined : stackedControls}
                    >
                      {@render actions(item, index)}
                    </div>{/if}
                </div>
              </div>
            {/if}
          </div>
        {/each}
      </div>
    </div>
    {#if filter && items.length === 0}{@render filter.empty()}{/if}
    <SortableNumbers {sortable} />
  </div>
{/if}
