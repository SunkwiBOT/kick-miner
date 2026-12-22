<script lang="ts">
  import { cn } from "$lib/utils";
  import Icon from "./Icon.svelte";
  import RichText from "./RichText.svelte";
  import Spinner from "./Spinner.svelte";
  import { IconName } from "../../lib/icons.constants";

  type ButtonFacesPropsType = {
    icon: IconName;
    size: number;
    label: string;
    busyLabel: string;
    busy: boolean;
    menu?: boolean;
  };

  let { icon, size, label, busyLabel, busy, menu = false }: ButtonFacesPropsType = $props();

  let fits = $state(false);

  const waiting = $derived(busy && fits);

  const measure = (face: HTMLElement): void => {
    fits = face.scrollWidth <= face.clientWidth;
  };
</script>

<!-- ! The label at rest sizes the button, waiting or not, so nothing around it ever moves: the
waiting label takes its place when it fits there, else the spinner alone replaces the icon. -->
<span class="relative inline-flex max-w-full min-w-0 items-center justify-center gap-[inherit]">
  <span
    class={cn("inline-flex min-w-0 items-center gap-[inherit]", waiting && "invisible")}
    aria-hidden={waiting || undefined}
  >
    {#if busy}<Spinner {size} />{:else}<Icon name={icon} {size} />{/if}
    <span class={menu ? "truncate" : undefined}>
      <RichText text={label} control={true} lead={icon} />
    </span>
    {#if menu}<Icon name={IconName.DOWN} {size} class={busy ? "invisible" : "opacity-50"} />{/if}
  </span>
  {#if busy && busyLabel}
    {#key busyLabel}
      <span
        class={cn(
          "absolute inset-0 flex items-center justify-center gap-[inherit]",
          !fits && "invisible",
        )}
        aria-hidden={!fits || undefined}
        {@attach measure}
      >
        <Spinner {size} /><RichText text={busyLabel} control={true} />
      </span>
    {/key}
  {/if}
</span>
