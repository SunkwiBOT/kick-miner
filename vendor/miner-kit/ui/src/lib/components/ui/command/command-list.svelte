<script lang="ts">
  import { Command as CommandPrimitive } from "bits-ui";
  import { cn } from "$lib/utils.js";
  import { edgeFade } from "../../../../components/ui/edge-fade.utils";

  let {
    ref = $bindable(null),
    class: className,
    ...restProps
  }: CommandPrimitive.ListProps = $props();
</script>

<CommandPrimitive.List
  bind:ref
  data-slot="command-list"
  class={cn("max-h-72 outline-none overflow-x-hidden overflow-y-auto", className)}
  {@attach edgeFade}
  {...restProps}
/>
