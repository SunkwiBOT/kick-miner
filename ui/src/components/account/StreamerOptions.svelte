<script lang="ts">
  import type { Snippet } from "svelte";

  import type { StreamerSettingsType } from "../../lib/bindings/StreamerSettingsType";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { StreamerOption } from "../../platform/streamer-options";
  import Setting from "../ui/Setting.svelte";

  // ! `beside`: what stands under them.
  type StreamerOptionsPropsType = {
    options: StreamerSettingsType;
    mixed?: StreamerOption[];
    onchange?: (option: StreamerOption) => void;
    beside?: Snippet;
  };

  let { options = $bindable(), mixed = [], onchange, beside }: StreamerOptionsPropsType = $props();

  const isMixed = $derived(mixed.includes(StreamerOption.ENABLED));
</script>

<Setting
  title={t.common_enabled()}
  checked={!isMixed && options.enabled}
  disabled={false}
  mark={isMixed ? t.streamer_option_mixed() : undefined}
  onchange={(value) => {
    options.enabled = value;
    onchange?.(StreamerOption.ENABLED);
  }}
/>
{@render beside?.()}
