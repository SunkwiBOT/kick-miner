<script lang="ts">
  import { buttonVariants } from "$lib/components/ui/button";
  import { cn } from "$lib/utils";
  import type { CampaignStateViewType } from "../../lib/accounts/campaign-states.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import Icon from "../ui/Icon.svelte";
  import ReasonPopover from "./ReasonPopover.svelte";

  // ! One « Why? » per campaign: what chose it (its reason's label and sentence), then what delays
  // it. A problem to fix is never told here: its own badge opens it (`LinkBadge`).
  type WhyBadgePropsType = {
    reasons: CampaignStateViewType[];
    delays: CampaignStateViewType[];
  };

  let { reasons, delays }: WhyBadgePropsType = $props();
</script>

{#if reasons.length + delays.length > 0}
  <ReasonPopover title={t.overview_why_campaign()} {reasons} {delays}>
    {#snippet trigger(props)}
      <button
        {...props}
        type="button"
        class={cn(
          buttonVariants({ variant: "ghost", size: "xs" }),
          "h-5 gap-1 rounded-4xl px-2 text-xs font-medium",
          "border-link/35 bg-primary-soft text-link not-disabled:not-aria-disabled:hover:text-link-hover aria-expanded:text-link-hover",
        )}
        data-why-trigger
      >
        <Icon name={IconName.HELP} size={12} />{t.overview_why()}
      </button>
    {/snippet}
  </ReasonPopover>
{/if}
