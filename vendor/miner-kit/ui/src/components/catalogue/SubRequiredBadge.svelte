<script lang="ts">
  import { subRequiredView } from "../../lib/badge-views.constants";
  import { badgeProps } from "../../lib/badge-views.utils";
  import Badge from "../ui/Badge.svelte";

  // ! `count`: the subscriptions it takes, bought or gifted.
  type SubRequiredBadgePropsType = { count: number; class?: string };

  let { count, class: className }: SubRequiredBadgePropsType = $props();
</script>

<Badge class={className} {...badgeProps(subRequiredView(count))} />
