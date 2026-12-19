<script lang="ts">
  import { cn } from "$lib/utils";
  import { avatarBackground } from "../../lib/avatar.utils";
  import PictureInitials from "./PictureInitials.svelte";
  import { PICTURE_INITIALS_CLASSES, PICTURE_SHAPES, type PictureKind } from "./picture.constants";

  type AvatarImagePropsType = {
    url: string | undefined | null;
    name: string;
    kind: PictureKind.PERSON | PictureKind.CHANNEL;
    // ! Its size and its initials' text size; the box and its centring are its own.
    class: string;
  };

  const BOX_CLASSES =
    "relative inline-grid shrink-0 place-items-center overflow-hidden bg-muted font-semibold leading-none uppercase";

  let { url, name, kind, class: className }: AvatarImagePropsType = $props();

  const corners = $derived(PICTURE_SHAPES[kind].corners);

  let failed = $state(false);

  $effect(() => {
    void url;
    failed = false;
  });
</script>

{#if url && !failed}
  <img
    data-picture={kind}
    class={cn(BOX_CLASSES, className, corners, "object-cover")}
    src={url}
    alt=""
    loading="lazy"
    onerror={() => (failed = true)}
  />
{:else}
  <span
    data-picture={kind}
    class={cn(BOX_CLASSES, className, corners, PICTURE_INITIALS_CLASSES)}
    style:background-color={avatarBackground(name)}
    aria-hidden="true"
  >
    <PictureInitials {name} ratio={null} />
  </span>
{/if}
