<script lang="ts">
  import {
    FILTER_OP_SYMBOLS,
    PredictionOption,
    U32_MAX,
  } from "../../../lib/accounts/predictions.constants";
  import { FILTER_BY_LABELS, STRATEGY_LABELS } from "../../../lib/accounts/predictions.utils";
  import { BetTiming } from "../../../lib/bindings/BetTiming";
  import { FilterBy } from "../../../lib/bindings/FilterBy";
  import { FilterOp } from "../../../lib/bindings/FilterOp";
  import type { PredictionSettingsType } from "../../../lib/bindings/PredictionSettingsType";
  import { Strategy } from "../../../lib/bindings/Strategy";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { boundNumberInput } from "../../../lib/input.utils";
  import { coreLimits } from "../../../lib/state/limits";
  import { Input } from "$lib/components/ui/input";
  import FormField from "../../ui/FormField.svelte";
  import Select from "../../ui/Select.svelte";
  import Setting from "../../ui/Setting.svelte";
  import { MenuAlign } from "../../ui/menu.constants";

  // ! A streamer's bets, in its options and in the group edit (`mixed` marks
  // what the edited streamers do not share).
  type PredictionOptionsPropsType = {
    predictions: PredictionSettingsType;
    // ! The app's own streamer options, the bet ones among them.
    mixed?: readonly string[];
    onchange?: (option: PredictionOption) => void;
  };

  type NumberFieldType = keyof Pick<
    PredictionSettingsType,
    | "percentage"
    | "max_points"
    | "min_points"
    | "delay_seconds"
    | "timing_percent"
    | "percentage_gap"
    | "min_bettors"
  >;

  let { predictions = $bindable(), mixed = [], onchange }: PredictionOptionsPropsType = $props();

  const limits = $derived(coreLimits());

  const strategyOptions = $derived(
    Object.values(Strategy).map((strategy) => ({
      value: strategy,
      label: STRATEGY_LABELS[strategy](),
      description: strategy === Strategy.SMART ? t.strategy_smart_hint() : undefined,
    })),
  );

  const filterByOptions = $derived(
    Object.values(FilterBy).map((by) => ({ value: by, label: FILTER_BY_LABELS[by]() })),
  );

  const filterOpOptions = Object.values(FilterOp).map((op) => ({
    value: op,
    label: FILTER_OP_SYMBOLS[op],
  }));

  const timingOptions = $derived([
    {
      value: BetTiming.AT_OPEN,
      label: t.bet_timing_at_open(),
      description: t.bet_timing_at_open_hint(),
    },
    {
      value: BetTiming.BEFORE_CLOSE,
      label: t.bet_timing_before_close(),
      description: t.bet_timing_before_close_hint(),
    },
    {
      value: BetTiming.PERCENT,
      label: t.bet_timing_percent(),
      description: t.bet_timing_percent_hint(),
    },
  ]);

  const isMixed = (option: PredictionOption): boolean => mixed.includes(option);

  const markOf = (option: PredictionOption): string | undefined =>
    isMixed(option) ? t.streamer_option_mixed() : undefined;

  const shown = <T,>(option: PredictionOption, value: T): T | null =>
    isMixed(option) ? null : value;

  const timing = $derived(shown(PredictionOption.TIMING, predictions.timing));

  const change = (option: PredictionOption, apply: () => void): void => {
    apply();
    onchange?.(option);
  };

  const setNumber = (
    option: PredictionOption,
    field: NumberFieldType,
    input: HTMLInputElement,
    min: number,
    max: number,
  ): void => {
    if (input.value.trim() === "" && isMixed(option)) {
      return;
    }

    const value = boundNumberInput(input, min, max);

    change(option, () => {
      predictions[field] = value;
    });
  };
</script>

{#snippet numberField(
  id: string,
  label: string,
  option: PredictionOption,
  field: NumberFieldType,
  min: number,
  max: number | undefined,
  hint: string | undefined,
)}
  <FormField {id} {label} {hint}>
    <Input
      {id}
      type="number"
      {min}
      {max}
      value={shown(option, predictions[field]) ?? ""}
      placeholder={markOf(option)}
      onchange={(event) => setNumber(option, field, event.currentTarget, min, max ?? U32_MAX)}
    />
  </FormField>
{/snippet}

<div class="flex flex-col gap-4">
  <Setting
    title={t.streamer_predictions_enabled()}
    description={t.streamer_predictions_warning()}
    checked={shown(PredictionOption.PREDICTIONS, predictions.enabled) ?? false}
    disabled={false}
    mark={markOf(PredictionOption.PREDICTIONS)}
    onchange={(value) => change(PredictionOption.PREDICTIONS, () => (predictions.enabled = value))}
  />
  {#if predictions.enabled || isMixed(PredictionOption.PREDICTIONS)}
    <FormField id="streamer-strategy" label={t.streamer_predictions_strategy()}>
      <Select
        id="streamer-strategy"
        value={shown(PredictionOption.STRATEGY, predictions.strategy)}
        options={strategyOptions}
        label={t.streamer_predictions_strategy()}
        placeholder={markOf(PredictionOption.STRATEGY)}
        align={MenuAlign.LEFT}
        onchange={(strategy) =>
          change(PredictionOption.STRATEGY, () => (predictions.strategy = strategy))}
      />
    </FormField>
    <FormField
      id="streamer-timing"
      label={t.streamer_predictions_timing()}
      hint={timingOptions.find((option) => option.value === timing)?.description}
    >
      <Select
        id="streamer-timing"
        value={timing}
        options={timingOptions}
        label={t.streamer_predictions_timing()}
        placeholder={markOf(PredictionOption.TIMING)}
        align={MenuAlign.LEFT}
        onchange={(value) => change(PredictionOption.TIMING, () => (predictions.timing = value))}
      />
    </FormField>
    <div class="grid grid-cols-2 gap-3">
      {@render numberField(
        "streamer-p1",
        t.streamer_predictions_percentage(),
        PredictionOption.PERCENTAGE,
        "percentage",
        limits.bet_percentage_min,
        limits.bet_percentage_max,
        undefined,
      )}
      {@render numberField(
        "streamer-p2",
        t.streamer_predictions_max(),
        PredictionOption.MAX_POINTS,
        "max_points",
        limits.bet_points_min,
        limits.bet_points_max,
        undefined,
      )}
      <div class={timing === BetTiming.AT_OPEN ? "col-span-2" : undefined}>
        {@render numberField(
          "streamer-p3",
          t.streamer_predictions_min(),
          PredictionOption.MIN_POINTS,
          "min_points",
          limits.bet_points_min,
          undefined,
          undefined,
        )}
      </div>
      {#if timing === BetTiming.BEFORE_CLOSE || timing === null}
        {@render numberField(
          "streamer-p4",
          t.streamer_predictions_delay(),
          PredictionOption.DELAY_SECONDS,
          "delay_seconds",
          limits.bet_delay_seconds_min,
          limits.bet_delay_seconds_max,
          undefined,
        )}
      {/if}
      {#if timing === BetTiming.PERCENT || timing === null}
        <div class={timing === null ? "col-span-2" : undefined}>
          {@render numberField(
            "streamer-p5",
            t.streamer_predictions_timing_percent(),
            PredictionOption.TIMING_PERCENT,
            "timing_percent",
            limits.bet_timing_percent_min,
            limits.bet_timing_percent_max,
            undefined,
          )}
        </div>
      {/if}
    </div>
    {#if predictions.strategy === Strategy.SMART || isMixed(PredictionOption.STRATEGY)}
      {@render numberField(
        "streamer-gap",
        t.streamer_predictions_gap(),
        PredictionOption.PERCENTAGE_GAP,
        "percentage_gap",
        limits.bet_gap_percent_min,
        limits.bet_gap_percent_max,
        t.streamer_predictions_gap_hint(),
      )}
      {@render numberField(
        "streamer-min-bettors",
        t.streamer_predictions_min_bettors(),
        PredictionOption.MIN_BETTORS,
        "min_bettors",
        limits.bet_min_bettors_min,
        limits.bet_min_bettors_max,
        t.streamer_predictions_min_bettors_hint(),
      )}
    {/if}
    <div class="flex flex-col">
      <Setting
        title={t.streamer_predictions_stealth()}
        description={t.streamer_predictions_stealth_hint()}
        checked={shown(PredictionOption.STEALTH, predictions.stealth) ?? false}
        disabled={false}
        mark={markOf(PredictionOption.STEALTH)}
        onchange={(value) => change(PredictionOption.STEALTH, () => (predictions.stealth = value))}
      />
      <Setting
        title={t.streamer_predictions_filter()}
        description={t.streamer_predictions_filter_hint()}
        checked={shown(PredictionOption.FILTER, Boolean(predictions.filter)) ?? false}
        disabled={false}
        mark={markOf(PredictionOption.FILTER)}
        onchange={(value) =>
          change(
            PredictionOption.FILTER,
            () =>
              (predictions.filter = value
                ? { by: FilterBy.ODDS, op: FilterOp.GTE, value: 1.5 }
                : undefined),
          )}
      />
    </div>
    {#if predictions.filter && !isMixed(PredictionOption.FILTER)}
      {@const filter = predictions.filter}
      <div class="grid grid-cols-[2fr_1fr_1fr] gap-3">
        <FormField id="streamer-filter-by" label={t.streamer_predictions_filter_by()}>
          <Select
            id="streamer-filter-by"
            value={shown(PredictionOption.FILTER_BY, filter.by)}
            options={filterByOptions}
            label={t.streamer_predictions_filter_by()}
            placeholder={markOf(PredictionOption.FILTER_BY)}
            align={MenuAlign.LEFT}
            onchange={(by) => change(PredictionOption.FILTER_BY, () => (filter.by = by))}
          />
        </FormField>
        <FormField id="streamer-filter-op" label={t.streamer_predictions_filter_op()}>
          <Select
            id="streamer-filter-op"
            value={shown(PredictionOption.FILTER_OP, filter.op)}
            options={filterOpOptions}
            label={t.streamer_predictions_filter_op()}
            placeholder={markOf(PredictionOption.FILTER_OP)}
            align={MenuAlign.LEFT}
            onchange={(op) => change(PredictionOption.FILTER_OP, () => (filter.op = op))}
          />
        </FormField>
        <FormField id="streamer-filter-value" label={t.streamer_predictions_filter_value()}>
          <Input
            id="streamer-filter-value"
            type="number"
            step="any"
            value={shown(PredictionOption.FILTER_VALUE, filter.value) ?? ""}
            placeholder={markOf(PredictionOption.FILTER_VALUE)}
            onchange={(event) => {
              const raw = event.currentTarget.value;

              if (raw.trim() === "" && isMixed(PredictionOption.FILTER_VALUE)) {
                return;
              }

              const value = Number(raw) || 0;

              event.currentTarget.value = String(value);
              change(PredictionOption.FILTER_VALUE, () => (filter.value = value));
            }}
          />
        </FormField>
      </div>
    {/if}
  {/if}
</div>
