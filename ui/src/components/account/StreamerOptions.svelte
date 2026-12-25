<script lang="ts">
  import { StreamerOption } from "../../lib/accounts/accounts.constants";
  import type { BettingStopType } from "../../lib/accounts/predictions.utils";
  import type { StreamerSettingsType } from "../../lib/bindings/StreamerSettingsType";
  import { t } from "../../lib/i18n/i18n.svelte";
  import Setting from "../ui/Setting.svelte";
  import PredictionOptions from "./points/PredictionOptions.svelte";

  type StreamerOptionsPropsType = {
    options: StreamerSettingsType;
    mixed?: StreamerOption[];
    onchange?: (option: StreamerOption) => void;
    lost?: number;
    stopped?: BettingStopType;
  };

  let {
    options = $bindable(),
    mixed = [],
    onchange,
    lost,
    stopped,
  }: StreamerOptionsPropsType = $props();

  const isMixed = (option: StreamerOption): boolean => mixed.includes(option);

  const markOf = (option: StreamerOption): string | undefined =>
    isMixed(option) ? t.streamer_option_mixed() : undefined;

  const shown = (option: StreamerOption, value: boolean): boolean | null =>
    isMixed(option) ? null : value;
</script>

<Setting
  title={t.common_enabled()}
  checked={shown(StreamerOption.ENABLED, options.enabled) ?? false}
  disabled={false}
  mark={markOf(StreamerOption.ENABLED)}
  onchange={(value) => {
    options.enabled = value;
    onchange?.(StreamerOption.ENABLED);
  }}
/>
<div class="border-t pt-4">
  <PredictionOptions
    bind:predictions={options.predictions}
    login={options.login}
    {mixed}
    {onchange}
    {lost}
    {stopped}
  />
</div>
