<script lang="ts">
  import { cn } from "$lib/utils";
  import { BadgeMeaning } from "../../lib/badge-meanings.constants";
  import { dotClasses } from "./badge.constants";

  type StatusDotPropsType = { meaning: BadgeMeaning };

  let { meaning }: StatusDotPropsType = $props();
</script>

<span class={cn("inline-block size-2 shrink-0 rounded-full", dotClasses(meaning))}></span>
