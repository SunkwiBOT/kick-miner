<script lang="ts">
  import AvatarImage from "./AvatarImage.svelte";
  import { AVATAR_CLASSES, type AvatarSize, PictureKind } from "./picture.constants";

  type AvatarPropsType = { url: string | undefined | null; name: string; size: AvatarSize };

  let { url, name, size }: AvatarPropsType = $props();
</script>

<AvatarImage {url} {name} kind={PictureKind.PERSON} class={AVATAR_CLASSES[size]} />
