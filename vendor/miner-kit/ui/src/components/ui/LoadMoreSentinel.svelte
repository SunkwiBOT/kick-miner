<script lang="ts">
  import TextButton from "./TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "./button.constants";
  import { IconName } from "../../lib/icons.constants";

  type LoadMoreSentinelPropsType = {
    label: string;
    busy: boolean;
    more: boolean;
    onmore: () => void;
  };

  let { label, busy, more, onmore }: LoadMoreSentinelPropsType = $props();

  // ! An entry is measured on the frame before its callback runs: a list that grew in between (a
  // source answering after another) has pushed the sentinel away, so it is measured again.
  const stillShown = (entry: IntersectionObserverEntry): boolean => {
    const box = entry.target.getBoundingClientRect();
    const root = entry.rootBounds;

    return root === null || (box.top < root.bottom && box.bottom > root.top);
  };

  const observe = (node: HTMLElement): (() => void) => {
    const observer = new IntersectionObserver((entries) => {
      if (entries.some((entry) => entry.isIntersecting && stillShown(entry))) {
        onmore();
      }
    });

    observer.observe(node);

    return () => observer.disconnect();
  };
</script>

<div class="flex justify-center pt-3" {@attach observe}>
  {#if !busy && more}
    <TextButton
      {label}
      icon={IconName.DOWN}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.SM}
      type={ButtonType.BUTTON}
      disabled={false}
      onclick={onmore}
    />
  {/if}
</div>
