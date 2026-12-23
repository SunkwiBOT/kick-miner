<script lang="ts" module>
  import type { Snippet } from "svelte";
  import { SvelteSet } from "svelte/reactivity";

  import type { PanelFoldType } from "./Panel.svelte";

  // ! `folds`: stacked, the module is one line, its title and its count, until it is opened, so a
  // list above it never hides it; `holds`, the selector a jump to its content looks for. Its panel
  // gets the fold to draw.
  export type PanelGridCellType = {
    key: string;
    wide: boolean;
    folds?: { holds?: string };
    panel: Snippet<[PanelFoldType | undefined]>;
  };

  // ! What the user opened, kept from one page or account to the next.
  const opened = new SvelteSet<string>();
</script>

<script lang="ts">
  import type { Attachment } from "svelte/attachments";

  import { cn } from "$lib/utils";

  type PanelGridPropsType = { cells: PanelGridCellType[] };

  let { cells }: PanelGridPropsType = $props();

  let stacked = $state(false);

  const followColumns: Attachment<HTMLElement> = (grid) => {
    const read = (): void => {
      stacked = getComputedStyle(grid).gridTemplateColumns.split(" ").length === 1;
    };
    const observer = new ResizeObserver(read);

    read();
    observer.observe(grid);

    return () => observer.disconnect();
  };

  const foldOf = ({ key, folds }: PanelGridCellType): PanelFoldType | undefined =>
    folds && stacked
      ? {
          open: opened.has(key),
          holds: folds.holds,
          toggle: () => {
            if (!opened.delete(key)) {
              opened.add(key);
            }
          },
        }
      : undefined;
</script>

<!-- ! One column per module, side by side as soon as each keeps its 20rem (`@2xl`, 42rem with the
gap), stacked below. -->
<div class="@container">
  <div class="grid gap-5 max-md:gap-4 @2xl:grid-cols-2" data-panel-layout {@attach followColumns}>
    {#each cells as cell (cell.key)}
      <div class={cn("@container flex min-w-0 flex-col *:flex-1", cell.wide && "@2xl:col-span-2")}>
        {@render cell.panel(foldOf(cell))}
      </div>
    {/each}
  </div>
</div>
