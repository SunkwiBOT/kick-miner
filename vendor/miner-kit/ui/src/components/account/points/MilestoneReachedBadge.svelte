<script lang="ts">
  import type { StreamerViewType } from "../../../lib/bindings/StreamerViewType";
  import { IconName } from "../../../lib/icons.constants";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { milestoneTitle } from "../../../lib/points/milestones.utils";
  import { BadgeMeaning } from "../../../lib/badge-meanings.constants";
  import Badge from "../../ui/Badge.svelte";

  type MilestoneReachedBadgePropsType = { view: StreamerViewType | undefined };

  let { view }: MilestoneReachedBadgePropsType = $props();

  const reached = $derived(view?.milestones_reached ?? []);
</script>

{#if reached.length > 0}<Badge
    text={t.event_kind_milestone_reached()}
    meaning={BadgeMeaning.DONE}
    icon={IconName.TARGET}
    hint={reached.map((milestone) => milestoneTitle(milestone, view?.login))}
  />{/if}
