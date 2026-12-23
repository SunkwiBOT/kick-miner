<script lang="ts">
  import type { StreamerSettingsType } from "../../lib/bindings/StreamerSettingsType";
  import PredictionOptions from "./points/PredictionOptions.svelte";

  // ! What « Add the channels I follow » gives the channels it adds: a channel's own switch is none
  // of it.
  let { options = $bindable() }: { options: StreamerSettingsType } = $props();
</script>

<PredictionOptions bind:predictions={options.predictions} />
