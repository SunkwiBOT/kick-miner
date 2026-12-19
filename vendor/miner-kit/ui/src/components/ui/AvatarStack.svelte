<script lang="ts">
  import { cn } from "$lib/utils";
  import Avatar from "./Avatar.svelte";
  import { AVATAR_STACK_OVERLAP_CLASSES, type StackedAvatarSize } from "./picture.constants";

  type AvatarStackPropsType = {
    people: { key: string; url: string | undefined | null; name: string }[];
    size: StackedAvatarSize;
  };

  let { people, size }: AvatarStackPropsType = $props();
</script>

<span class={cn("flex shrink-0", AVATAR_STACK_OVERLAP_CLASSES[size])}>
  {#each people as person (person.key)}
    <!-- ! A flex box is exactly its picture's size; an inline or block one takes the line's
    height and draws the ring off centre. -->
    <span class="flex rounded-full ring-2 ring-background">
      <Avatar url={person.url} name={person.name} {size} />
    </span>
  {/each}
</span>
