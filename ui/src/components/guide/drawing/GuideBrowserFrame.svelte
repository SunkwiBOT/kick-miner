<script lang="ts">
  import type { Snippet } from "svelte";

  // ! The browser's own chrome around a drawn page: a tab, the address bar and, in the toolbar,
  // the icon of the extension the guide installs.
  type GuideBrowserFramePropsType = {
    firefox: boolean;
    address: string;
    toolbar: Snippet;
    children: Snippet;
  };

  let { firefox, address, toolbar, children }: GuideBrowserFramePropsType = $props();
</script>

<div class="flex items-center gap-2 border-b border-white/10 bg-(--guide-chrome) px-3 py-1.5">
  <span class={`h-2.5 w-24 bg-white/15 ${firefox ? "rounded-xs" : "rounded-t-md rounded-b-none"}`}
  ></span>
</div>
<div class="flex items-center gap-2 border-b border-white/10 bg-(--guide-bar) px-3 py-1.5">
  <span
    class={`flex-1 truncate bg-white/10 px-3 py-1 text-[11px] text-white/70 ${firefox ? "rounded-xs" : "rounded-full"}`}
  >
    {address}
  </span>
  {@render toolbar()}
</div>
<div class="relative h-full">
  {@render children()}
</div>
