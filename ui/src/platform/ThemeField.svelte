<script lang="ts">
  import type { GlobalSettingsType } from "../lib/bindings/GlobalSettingsType";

  // ! Kick Miner has one theme: no setting.
  type ThemeFieldPropsType = { draft: GlobalSettingsType };

  let { draft = $bindable() }: ThemeFieldPropsType = $props();
</script>
