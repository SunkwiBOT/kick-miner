<script lang="ts">
  import type { Snippet } from "svelte";

  import { buttonVariants } from "$lib/components/ui/button";
  import { cn } from "$lib/utils";
  import type { CampaignStateViewType } from "../../lib/accounts/campaign-states.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import Icon from "../ui/Icon.svelte";
  import ReasonPopover from "./ReasonPopover.svelte";

  // ! One « Why? » per campaign: what chose it (its reason's label and sentence), then what delays
  // it, or, for a campaign kept out (`title`), what keeps it out and what the user can do about it
  // (`action`).
  type WhyBadgePropsType = {
    title?: string;
    reasons: CampaignStateViewType[];
    delays: CampaignStateViewType[];
    action?: Snippet;
  };

  let { title = t.overview_why_campaign(), reasons, delays, action }: WhyBadgePropsType = $props();
</script>

{#if reasons.length + delays.length > 0}
  <ReasonPopover {title} {reasons} {delays} {action}>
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
