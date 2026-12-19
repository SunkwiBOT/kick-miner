<script lang="ts">
  import type { Snippet } from "svelte";

  import { number } from "../../lib/format.utils";
  import Icon from "./Icon.svelte";
  import Part from "./Part.svelte";
  import Parts from "./Parts.svelte";
  import { BalanceAlign } from "./ui.constants";
  import { IconName } from "../../lib/icons.constants";

  type PointsBalancePropsType = {
    balance: number;
    earned: number;
    align: BalanceAlign;
    // ! The platform's own figure beside the session's earnings.
    extra?: Snippet;
    children?: Snippet;
  };

  let { balance, earned, align, extra, children }: PointsBalancePropsType = $props();

  const end = $derived(align === BalanceAlign.END);
</script>

<span
  data-slot="points-balance"
  class={[
    "flex shrink-0 flex-col gap-0.5",
    end ? "min-w-22 items-end text-right" : "items-start text-left",
  ]}
>
  <span class="inline-flex items-center gap-1 font-semibold tabular-nums">
    <span class="text-link"><Icon name={IconName.CHANNEL_POINTS} size={14} /></span>{number(
      balance,
    )}
  </span>
  {#if earned > 0 || extra}
    <Parts class="text-xs text-muted-foreground tabular-nums">
      {#if earned > 0}<Part class="items-center">
          <span class="inline-flex items-center gap-1 font-semibold text-success-foreground">
            <Icon name={IconName.CHANNEL_POINTS} size={12} />+{number(earned)}
          </span>
        </Part>{/if}
      {#if extra}<Part>{@render extra()}</Part>{/if}
    </Parts>
  {/if}
  {#if children}<span
      class={["flex flex-col text-xs text-muted-foreground", end ? "items-end" : "items-start"]}
    >
      {@render children()}
    </span>{/if}
</span>
