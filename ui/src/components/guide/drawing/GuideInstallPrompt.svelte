<script lang="ts">
  import type { Snippet } from "svelte";

  import { t } from "../../../lib/i18n/i18n.svelte";

  // ! The browser's own prompt to add an extension, over its store page: the extension, what it
  // may do (`note`), and the button the pointer clicks (`target`, ringed by `ring`).
  type GuideInstallPromptPropsType = {
    name: string;
    note: string;
    target: string;
    ring: string;
    icon: Snippet<[string]>;
  };

  let { name, note, target, ring, icon }: GuideInstallPromptPropsType = $props();
</script>

<div class="absolute inset-0 flex items-start justify-center bg-black/35 pt-6">
  <div class="w-72 rounded-lg border border-white/10 bg-(--guide-chrome) p-4 text-white shadow-lg">
    <p class="flex items-center gap-2 text-sm font-semibold">
      {@render icon("size-4")}
      {name}
    </p>
    <p class="mt-2 text-xs text-white/70">{note}</p>
    <div class="mt-3 flex justify-end gap-2">
      <span class="rounded-full border border-white/20 px-3 py-1 text-xs">
        {t.login_extension_guide_cancel()}
      </span>
      <span
        class={`rounded-full border border-primary px-3 py-1 text-xs text-primary ${ring}`}
        data-guide-target={target}
      >
        {t.login_extension_guide_add_extension()}
      </span>
    </div>
  </div>
</div>
