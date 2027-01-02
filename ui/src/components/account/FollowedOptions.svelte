<script lang="ts">
  import type { Snippet } from "svelte";

  import type { StreamerSettingsType } from "../../lib/bindings/StreamerSettingsType";

  // ! What « Add the channels I follow » gives the channels it adds: on Kick, their strategies alone
  // (`beside`).
  let {
    options: _options = $bindable(),
    beside,
  }: { options: StreamerSettingsType; beside: Snippet } = $props();
</script>

{@render beside()}
