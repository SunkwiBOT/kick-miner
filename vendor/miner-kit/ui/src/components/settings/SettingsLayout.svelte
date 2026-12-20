<script lang="ts" module>
  import type { IconName } from "../../lib/icons.constants";

  export type SummaryEntryType<T extends string> = {
    key: T;
    label: () => string;
    // ! None when its label's brand logo is its picture (the product site's section).
    icon?: IconName;
    // ! A destructive entry (removing the account, say): red at rest, hover and active, never
    // the summary's usual tint.
    danger?: boolean;
  };
</script>

<script lang="ts" generics="T extends string">
  import type { Snippet } from "svelte";

  import { Card } from "$lib/components/ui/card";
  import { cn } from "$lib/utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { showSection } from "../../lib/state/section-spy.svelte";
  import Icon from "../ui/Icon.svelte";
  import RichText from "../ui/RichText.svelte";
  import StickyColumn from "../ui/StickyColumn.svelte";
  import { edgeFade } from "../ui/edge-fade.utils";
  import { StickyFrom } from "../ui/sticky-column.constants";

  // ! A settings page: its summary, then its sections. Wide, the summary is a sticky column beside
  // them; narrow, a scrolling row above them. Both switch at the same container width, here only,
  // so a summary in its narrow column is never still a row. `shown` is the section the page's spy
  // reports. A menu of the page's own sections, like the sidebar's entries: buttons with a hover
  // and a current style, never underlined links, on the same card surface as the page's modules.
  // `readable`: the sections keep a reading width, centred with the summary.
  type SettingsLayoutPropsType = {
    entries: SummaryEntryType<T>[];
    shown: string;
    readable: boolean;
    children: Snippet;
  };

  let { entries, shown, readable, children }: SettingsLayoutPropsType = $props();
</script>

<div
  class={cn(
    "grid items-start gap-6",
    readable
      ? "@5xl:grid-cols-[13rem_minmax(0,46rem)] @5xl:justify-center"
      : "@5xl:grid-cols-[13rem_minmax(0,1fr)]",
  )}
>
  <StickyColumn from={StickyFrom.W5XL} fill={false}>
    <Card class="gap-0 p-1.5 [--card-spacing:--spacing(1.5)]">
      <nav
        class="flex gap-1 overflow-x-auto @5xl:flex-col"
        aria-label={t.settings_section_summary()}
        data-settings-toc
        {@attach edgeFade}
      >
        {#each entries as entry (entry.key)}
          <button
            type="button"
            class={cn(
              "flex shrink-0 cursor-pointer items-start gap-2 rounded-md px-3 py-2 text-left text-sm",
              entry.danger
                ? "text-destructive-foreground [--button-hover:color-mix(in_oklab,var(--destructive)_16%,transparent)] [--button-active:color-mix(in_oklab,var(--destructive)_22%,transparent)] hover:bg-[image:linear-gradient(var(--button-hover),var(--button-hover))] active:bg-[image:linear-gradient(var(--button-active),var(--button-active))]"
                : "text-muted-foreground hover:bg-accent hover:text-foreground",
              shown === entry.key &&
                (entry.danger
                  ? "bg-destructive/15 font-semibold"
                  : "bg-primary/15 font-semibold text-link"),
            )}
            aria-current={shown === entry.key ? "location" : undefined}
            onclick={() => showSection(entry.key)}
          >
            <!-- ! A label that wraps keeps its icon on its first line. -->
            {#if entry.icon}<span class="flex h-lh shrink-0 items-center">
                <Icon name={entry.icon} size={15} />
              </span>{/if}<RichText text={entry.label()} control={true} lead={entry.icon} />
          </button>
        {/each}
      </nav>
    </Card>
  </StickyColumn>
  {@render children()}
</div>
