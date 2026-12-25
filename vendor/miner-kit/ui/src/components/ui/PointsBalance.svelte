<script lang="ts">
  import type { Snippet } from "svelte";

  import { number } from "../../lib/format.utils";
  import Part from "./Part.svelte";
  import Parts from "./Parts.svelte";
  import PointsAmount from "./PointsAmount.svelte";
  import { BalanceAlign } from "./ui.constants";

  type PointsBalancePropsType = {
    login: string;
    balance: number;
    earned: number;
    align: BalanceAlign;
    // ! The platform's own figure beside the session's earnings.
    extra?: Snippet;
    children?: Snippet;
  };

  let { login, balance, earned, align, extra, children }: PointsBalancePropsType = $props();

  const ALIGN_CLASSES: Record<BalanceAlign, string> = {
    [BalanceAlign.START]: "items-start text-left",
    [BalanceAlign.END]: "min-w-26 items-end text-right",
    [BalanceAlign.WRAP]: "items-start text-left @sm:min-w-26 @sm:items-end @sm:text-right",
  };
</script>

<span data-slot="points-balance" class={["flex shrink-0 flex-col gap-0.5", ALIGN_CLASSES[align]]}>
  <PointsAmount text={number(balance)} {login} />
  {#if earned > 0 || extra}
    <Parts class="text-xs text-muted-foreground tabular-nums">
      {#if earned > 0}<Part class="items-center">
          <span class="text-success-foreground">
            <PointsAmount text={`+${number(earned)}`} {login} />
          </span>
        </Part>{/if}
      {#if extra}<Part>{@render extra()}</Part>{/if}
    </Parts>
  {/if}
  {#if children}<span
      class={[
        "flex flex-col text-xs text-muted-foreground",
        align === BalanceAlign.END ? "items-end" : "items-start",
      ]}
    >
      {@render children()}
    </span>{/if}
</span>
