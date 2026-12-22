<script lang="ts">
  import type { Snippet } from "svelte";

  import { t } from "../../../lib/i18n/i18n.svelte";
  import GuideBone from "./GuideBone.svelte";

  // ! An extension's page in the browser's store, Firefox's or the Chrome Web Store's: its icon,
  // name and summary (placeholder lines without one), and the install button the pointer clicks (`target`, ringed by `ring`).
  type GuideStorePagePropsType = {
    firefox: boolean;
    name: string;
    summary?: string;
    target: string;
    ring: string;
    icon: Snippet<[string]>;
  };

  let { firefox, name, summary, target, ring, icon }: GuideStorePagePropsType = $props();
</script>

<div class="flex h-full flex-col bg-(--guide-store-page) text-(--guide-store-text)">
  {#if firefox}
    <div class="flex items-center gap-3 bg-(--guide-firefox-header) px-5 py-2">
      <GuideBone class="h-2.5 w-20 bg-white/50" />
      <GuideBone class="h-2 w-12 bg-white/25" />
      <GuideBone class="h-2 w-12 bg-white/25" />
      <GuideBone class="ml-auto h-4 w-28 rounded-full bg-white/15" />
    </div>
  {:else}
    <div class="flex items-center gap-3 border-b border-black/10 px-5 py-2">
      <GuideBone class="h-4 w-4 rounded-full bg-black/15" />
      <GuideBone class="h-2.5 w-24 bg-black/20" />
      <GuideBone class="ml-auto h-4 w-40 rounded-full bg-black/8" />
    </div>
  {/if}
  <div class="relative flex flex-col gap-3 px-6 py-4">
    <div class="flex items-center gap-3">
      <span class="grid size-10 place-items-center rounded-md bg-black/5">
        {@render icon("size-7")}
      </span>
      <div class="flex flex-col gap-1.5">
        <span class="text-base font-semibold">{name}</span>
        <GuideBone class="h-1.5 w-28 bg-black/15" />
      </div>
      <span
        class={`ml-auto rounded-full px-4 py-1.5 text-xs font-semibold text-white ${firefox ? "bg-(--guide-firefox-store)" : "bg-(--guide-chrome-store)"} ${ring}`}
        data-guide-target={target}
      >
        {firefox
          ? t.login_extension_guide_add_to_firefox()
          : t.login_extension_guide_add_to_chrome()}
      </span>
    </div>
    <div class="flex items-center gap-2">
      <GuideBone class="h-2 w-16 bg-amber-400/60" />
      <GuideBone class="h-1.5 w-10 bg-black/15" />
      <GuideBone class="h-1.5 w-14 bg-black/15" />
    </div>
    {#if summary}
      <p class="line-clamp-2 max-w-[70%] text-[11px] leading-snug opacity-70">{summary}</p>
    {:else}
      <div class="flex max-w-[70%] flex-col gap-1.5">
        <GuideBone class="h-1.5 w-full bg-black/15" />
        <GuideBone class="h-1.5 w-2/3 bg-black/15" />
      </div>
    {/if}
    <div class="flex gap-3 border-b border-black/10 pb-1.5">
      <GuideBone class="h-1.5 w-12 bg-black/25" />
      <GuideBone class="h-1.5 w-12 bg-black/12" />
      <GuideBone class="h-1.5 w-12 bg-black/12" />
    </div>
    <div class="flex gap-3">
      <GuideBone class="aspect-video w-1/2 bg-black/8" />
      <div class="flex flex-1 flex-col gap-1.5">
        <GuideBone class="h-1.5 w-full bg-black/12" />
        <GuideBone class="h-1.5 w-11/12 bg-black/12" />
        <GuideBone class="h-1.5 w-4/5 bg-black/12" />
        <GuideBone class="h-1.5 w-2/3 bg-black/12" />
      </div>
    </div>
  </div>
</div>
