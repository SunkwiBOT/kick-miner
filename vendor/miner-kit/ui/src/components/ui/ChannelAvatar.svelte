<script lang="ts">
  import { cn } from "$lib/utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import AvatarImage from "./AvatarImage.svelte";
  import {
    AVATAR_CLASSES,
    type AvatarSize,
    LIVE_TAG,
    LIVE_TAG_CLASSES,
    PictureKind,
  } from "./picture.constants";

  type ChannelAvatarPropsType = {
    url: string | undefined | null;
    name: string;
    size: AvatarSize;
    live: boolean;
    // ! A frame's colour, drawn on the picture's own corners (`AvatarImage`).
    ring?: string;
  };

  let { url, name, size, live, ring }: ChannelAvatarPropsType = $props();

  const tagged = $derived(live && LIVE_TAG_CLASSES[size] !== undefined);
</script>

<span class="relative inline-flex shrink-0">
  <AvatarImage {url} {name} kind={PictureKind.CHANNEL} class={AVATAR_CLASSES[size]} {ring} />
  {#if tagged}
    <span
      class={cn(
        "absolute -bottom-1 left-1/2 -translate-x-1/2 rounded-sm bg-live font-bold tracking-wide text-live-foreground uppercase ring-2 ring-card",
        LIVE_TAG_CLASSES[size],
      )}
      aria-hidden="true"
    >
      {LIVE_TAG}
    </span>
  {/if}
  {#if tagged}<span class="sr-only">{t.common_live()}</span>{/if}
</span>
