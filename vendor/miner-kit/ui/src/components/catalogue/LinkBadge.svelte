<script lang="ts">
  import { badgeVariants } from "$lib/components/ui/badge";
  import { cn } from "$lib/utils";
  import { LinkFacet } from "../../lib/accounts/campaign-groups.constants";
  import { linkProblemView } from "../../lib/accounts/campaign-states.utils";
  import { BadgeMeaning } from "../../lib/badge-meanings.constants";
  import { LINK_UNKNOWN_VIEW, NOT_LINKED_VIEW } from "../../lib/badge-views.constants";
  import { badgeProps } from "../../lib/badge-views.utils";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import type { CampaignType } from "../../lib/bindings/CampaignType";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import ReasonPopover from "../account/ReasonPopover.svelte";
  import Badge from "../ui/Badge.svelte";
  import Icon from "../ui/Icon.svelte";
  import { BADGE_KIND_VARIANTS, BadgeKind, badgeClasses } from "../ui/badge.constants";
  import LinkGameButton from "./LinkGameButton.svelte";

  // ! `linkFacet` gives the state: the same rule the core ranks "linked first" by. With `problem`,
  // a badge that is not « Linked » opens what is wrong for that account and « Link the publisher
  // account »; without (a card that is a button itself), it only says it.
  type LinkBadgePropsType = {
    link: LinkFacet;
    problem?: { account: AccountSnapshotType; campaign: CampaignType; inSheet: boolean };
  };

  let { link, problem }: LinkBadgePropsType = $props();
</script>

{#if link === LinkFacet.LINKED}
  <Badge
    text={t.dashboard_linked()}
    meaning={BadgeMeaning.ACTIVE}
    icon={IconName.LINK}
    hint={t.badge_hint_linked()}
  />
{:else if link !== LinkFacet.NO_LINK}
  {#if problem}
    {@const { account, campaign, inSheet } = problem}
    {@const view = linkProblemView(account, campaign, link, inSheet)}
    <ReasonPopover title={t.link_problem_title()} reasons={[view]}>
      {#snippet trigger(props)}
        <button
          {...props}
          type="button"
          class={cn(
            badgeVariants({ variant: BADGE_KIND_VARIANTS[BadgeKind.BADGE] }),
            badgeClasses(view.meaning),
            "h-auto min-h-5 max-w-full cursor-pointer font-semibold whitespace-normal hover:border-current aria-expanded:border-current",
          )}
          data-meaning={view.meaning}
          data-link-problem={link}
        >
          <Icon name={view.icon} size={12} />{view.text}
        </button>
      {/snippet}
      {#snippet action()}<LinkGameButton {account} {campaign} />{/snippet}
    </ReasonPopover>
  {:else}
    <Badge {...badgeProps(link === LinkFacet.NOT_LINKED ? NOT_LINKED_VIEW : LINK_UNKNOWN_VIEW)} />
  {/if}
{/if}
