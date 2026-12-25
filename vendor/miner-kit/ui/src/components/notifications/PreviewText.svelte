<script lang="ts">
  import { cn } from "$lib/utils";
  import { NotificationStyle } from "../../lib/bindings/NotificationStyle";
  import type { PreviewSegmentType } from "../../lib/notifications/preview.utils";
  import ExternalAnchor from "../ui/ExternalAnchor.svelte";

  type PreviewTextPropsType = { segments: PreviewSegmentType[]; linkClass: string };

  let { segments, linkClass }: PreviewTextPropsType = $props();

  // ! As both clients draw them; a spoiler stays hidden until pointed at, as a click reveals it there.
  const STYLE_CLASSES: Record<NotificationStyle, string> = {
    [NotificationStyle.BOLD]: "font-semibold",
    [NotificationStyle.ITALIC]: "italic",
    [NotificationStyle.UNDERLINE]: "underline",
    [NotificationStyle.STRIKE]: "line-through",
    [NotificationStyle.CODE]: "rounded-sm bg-black/30 px-1 font-mono text-[0.85em]",
    [NotificationStyle.CODE_BLOCK]:
      "my-1 block rounded-[4px] border border-black/40 bg-black/30 p-2 font-mono text-[0.85em] whitespace-pre-wrap",
    [NotificationStyle.SPOILER]:
      "rounded-sm bg-black/70 text-transparent transition-colors hover:bg-black/20 hover:text-inherit",
  };

  const styled = (part: PreviewSegmentType): string =>
    cn(part.styles.map((style) => STYLE_CLASSES[style]));
</script>

{#snippet text(part: PreviewSegmentType)}
  {#if part.styles.length > 0}<span class={styled(part)}>{part.text}</span>{:else}{part.text}{/if}
{/snippet}

{#each segments as part, index (index)}{#if part.mention}<span
      class={cn("rounded-[3px] bg-[#3c4270] px-0.5 font-medium text-[#c9cdfb]", styled(part))}
      data-mention
    >
      {part.text}
    </span>{:else if part.href}<ExternalAnchor url={part.href} class={linkClass}>
      {@render text(part)}
    </ExternalAnchor>{:else}{@render text(part)}{/if}{/each}
