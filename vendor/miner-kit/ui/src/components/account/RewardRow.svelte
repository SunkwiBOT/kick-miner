<script lang="ts">
  import type { Snippet } from "svelte";
  import { cn } from "$lib/utils";
  import { REWARD_KINDS } from "../../lib/accounts/reward-priority.utils";
  import type { BenefitKind } from "../../lib/bindings/BenefitKind";
  import type { RewardCountType } from "../../lib/catalogue/campaign-progress.utils";
  import { shownName } from "../../lib/i18n/i18n.svelte";
  import Badge from "../ui/Badge.svelte";
  import ProgressLine from "../ui/ProgressLine.svelte";
  import Thumb from "../ui/Thumb.svelte";
  import { BadgeLook } from "../ui/badge.constants";
  import { PictureKind, ThumbSize } from "../ui/picture.constants";
  import {
    dropLook,
    ProgressFill,
    ProgressLayout,
    RAISED_CLASSES,
    STRETCHED_BUTTON_CLASSES,
  } from "../ui/ui.constants";

  // ! One reward and its own bar (the « Now » block, a Drops order row, a Drop of a campaign not
  // known yet): its picture, its name, its type, then the bar and its count. With `open`, the
  // whole row opens its campaign's sheet, its own badges (`extra`) raised above. A row
  // too narrow for the bar and its count beside the picture puts the bar under both.
  type RewardRowPropsType = {
    id: string;
    name: string;
    image: string | undefined;
    imageName: string;
    kind: BenefitKind | undefined;
    count: RewardCountType;
    farmed: boolean;
    fill: ProgressFill;
    open: { label: string; open: () => void } | null;
    extra?: Snippet;
  };

  let { id, name, image, imageName, kind, count, farmed, fill, open, extra }: RewardRowPropsType =
    $props();

  const kindView = $derived(kind ? REWARD_KINDS[kind] : null);
</script>

<div
  class={cn(
    "@container relative isolate rounded-lg border p-2 transition-colors",
    farmed ? "border-primary/50 bg-primary/10" : "bg-muted/40",
    open && "hover:bg-accent has-focus-visible:bg-accent",
  )}
  data-campaign-reward={id}
>
  <span class="grid grid-cols-[auto_minmax(0,1fr)] items-center gap-x-2.5 gap-y-1">
    <span class="row-span-2 flex @max-[14rem]:row-span-1">
      <Thumb
        src={image}
        kind={PictureKind.TILE}
        size={ThumbSize.MD}
        fallback={{ name: imageName }}
      />
    </span>
    <span class="flex min-w-0 flex-wrap items-center gap-x-2 gap-y-1">
      {#if open}
        {@const target = open}
        <button
          class={cn(
            STRETCHED_BUTTON_CLASSES,
            "min-w-0 cursor-pointer truncate text-xs font-semibold",
          )}
          type="button"
          aria-label={target.label}
          translate="no"
          onclick={target.open}
        >
          {shownName(name)}
        </button>
      {:else}
        <span class="truncate text-xs font-semibold" translate="no">{shownName(name)}</span>
      {/if}
      {#if kindView?.named || extra}<span
          class={cn(open && RAISED_CLASSES, "flex flex-wrap items-center gap-x-2 gap-y-1")}
        >
          {#if kindView?.named}<Badge
              text={kindView.label()}
              meaning={BadgeLook.REWARD_KIND}
              hint={kindView.hint()}
            />{/if}
          {@render extra?.()}
        </span>{/if}
    </span>
    <span class="min-w-0 @max-[14rem]:col-span-2">
      <ProgressLine
        current={count.current}
        required={count.required}
        label={count.label}
        layout={ProgressLayout.BESIDE}
        look={dropLook(farmed)}
        {fill}
      />
    </span>
  </span>
</div>
