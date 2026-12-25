<script lang="ts">
  import {
    FILTER_OP_SYMBOLS,
    PredictionOption,
    U32_MAX,
  } from "../../../lib/accounts/predictions.constants";
  import {
    activeValue,
    FILTER_BY_LABELS,
    STRATEGY_LABELS,
    switchValue,
    type BettingStopType,
  } from "../../../lib/accounts/predictions.utils";
  import type { BetFilterType } from "../../../lib/bindings/BetFilterType";
  import { BetTiming } from "../../../lib/bindings/BetTiming";
  import { FilterBy } from "../../../lib/bindings/FilterBy";
  import { FilterOp } from "../../../lib/bindings/FilterOp";
  import type { PredictionSettingsType } from "../../../lib/bindings/PredictionSettingsType";
  import { Strategy } from "../../../lib/bindings/Strategy";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { boundNumberInput } from "../../../lib/input.utils";
  import { points } from "../../../lib/format.utils";
  import { coreLimits } from "../../../lib/state/limits";
  import { strong } from "../../../lib/text.utils";
  import { Input } from "$lib/components/ui/input";
  import FormField from "../../ui/FormField.svelte";
  import Select from "../../ui/Select.svelte";
  import Setting from "../../ui/Setting.svelte";
  import SwitchedPart from "../../ui/SwitchedPart.svelte";
  import { MenuAlign } from "../../ui/menu.constants";
  import BetRules from "./BetRules.svelte";
  import BettingStopped from "./BettingStopped.svelte";

  // ! A streamer's bets, in its options and in the group edit (`mixed` marks
  // what the edited streamers do not share).
  type PredictionOptionsPropsType = {
    predictions: PredictionSettingsType;
    // ! The one channel these options are for, none when several share them.
    login?: string;
    // ! The app's own streamer options, the bet ones among them.
    mixed?: readonly string[];
    onchange?: (option: PredictionOption) => void;
    // ! What the channel's bets have lost so far, once a limit counts them.
    lost?: number;
    stopped?: BettingStopType;
    // ! A virtual strategy's own: its switch stands in its header, and it has no loss limit.
    virtual?: boolean;
    // ! Several sets of options can stand on one screen.
    id?: string;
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
    | "min_elapsed_seconds"
  >;

  let {
    predictions = $bindable(),
    login,
    mixed = [],
    onchange,
    lost,
    stopped,
    virtual = false,
    id: prefix = "streamer",
  }: PredictionOptionsPropsType = $props();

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
      description: t.bet_timing_at_open_hint({
        smart: strong(t.strategy_smart()),
        table: strong(t.strategy_rules()),
      }),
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
    {
      value: BetTiming.WHEN_READY,
      label: t.bet_timing_when_ready(),
      description: virtual
        ? t.bet_timing_when_ready_virtual_hint()
        : t.bet_timing_when_ready_hint(),
    },
  ]);

  const isMixed = (option: PredictionOption): boolean => mixed.includes(option);

  const markOf = (option: PredictionOption): string | undefined =>
    isMixed(option) ? t.streamer_option_mixed() : undefined;

  const shown = <T,>(option: PredictionOption, value: T): T | null =>
    isMixed(option) ? null : value;

  const timing = $derived(shown(PredictionOption.TIMING, predictions.timing));
  const strategy = $derived(shown(PredictionOption.STRATEGY, predictions.strategy));
  // ! Without the stake of its own the grid's next field takes the first place.
  const fieldsBeforeMinimum = $derived(strategy !== Strategy.RULES);
  const minOddsFloor = $derived(limits.bet_min_odds_min_hundredths / 100);
  const FILTER: BetFilterType = { by: FilterBy.ODDS, op: FilterOp.GTE, value: 1.5 };

  const betting = $derived(predictions.enabled || isMixed(PredictionOption.PREDICTIONS));
  const filtered = $derived(
    shown(PredictionOption.FILTER, activeValue(predictions, "filter") !== null) ?? false,
  );
  const filter = $derived(predictions.filter ?? FILTER);
  const minOddsOn = $derived(
    shown(PredictionOption.MIN_ODDS, activeValue(predictions, "min_odds") !== null) ?? false,
  );
  const minOddsDefault = $derived(limits.bet_min_odds_default_hundredths / 100);
  const limited = $derived(
    shown(PredictionOption.LOSS_LIMIT, activeValue(predictions, "loss_limit") !== null) ?? false,
  );
  const lossLimit = $derived(predictions.loss_limit ?? limits.bet_loss_limit_default);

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

  const setMinOdds = (input: HTMLInputElement): void => {
    const value = boundNumberInput(input, minOddsFloor, limits.bet_min_odds_max, 2);

    change(PredictionOption.MIN_ODDS, () => (predictions.min_odds = value));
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
  {#if !virtual}
    <Setting
      title={t.streamer_predictions_enabled()}
      description={t.streamer_predictions_warning()}
      checked={shown(PredictionOption.PREDICTIONS, predictions.enabled) ?? false}
      disabled={false}
      mark={markOf(PredictionOption.PREDICTIONS)}
      onchange={(value) =>
        change(PredictionOption.PREDICTIONS, () => (predictions.enabled = value))}
    />
  {/if}
  <SwitchedPart on={betting} class="flex flex-col gap-4">
    <FormField id="{prefix}-strategy" label={t.streamer_predictions_strategy()}>
      <Select
        id="{prefix}-strategy"
        value={shown(PredictionOption.STRATEGY, predictions.strategy)}
        options={strategyOptions}
        label={t.streamer_predictions_strategy()}
        placeholder={markOf(PredictionOption.STRATEGY)}
        align={MenuAlign.LEFT}
        onchange={(strategy) =>
          change(PredictionOption.STRATEGY, () => (predictions.strategy = strategy))}
      />
    </FormField>
    {#if strategy === Strategy.OUTCOME_TITLE}
      <FormField
        id="{prefix}-outcome-title"
        label={t.streamer_outcome_title()}
        hint={t.streamer_outcome_title_hint()}
        error={!isMixed(PredictionOption.OUTCOME_TITLE) && predictions.outcome_title.trim() === ""
          ? t.streamer_outcome_title_empty()
          : undefined}
      >
        <Input
          id="{prefix}-outcome-title"
          maxlength={limits.bet_title_max_length}
          value={shown(PredictionOption.OUTCOME_TITLE, predictions.outcome_title) ?? ""}
          placeholder={markOf(PredictionOption.OUTCOME_TITLE)}
          oninput={(event) =>
            change(
              PredictionOption.OUTCOME_TITLE,
              () => (predictions.outcome_title = event.currentTarget.value),
            )}
        />
      </FormField>
    {:else if strategy === Strategy.RULES}
      <BetRules
        id={prefix}
        rules={shown(PredictionOption.RULES, predictions.rules) ?? []}
        mark={markOf(PredictionOption.RULES)}
        onchange={(rules) => change(PredictionOption.RULES, () => (predictions.rules = rules))}
      />
    {/if}
    <FormField
      id="{prefix}-timing"
      label={t.streamer_predictions_timing()}
      hint={timingOptions.find((option) => option.value === timing)?.description}
    >
      <Select
        id="{prefix}-timing"
        value={timing}
        options={timingOptions}
        label={t.streamer_predictions_timing()}
        placeholder={markOf(PredictionOption.TIMING)}
        align={MenuAlign.LEFT}
        onchange={(value) => change(PredictionOption.TIMING, () => (predictions.timing = value))}
      />
    </FormField>
    <div class="grid grid-cols-2 gap-3">
      {#if strategy !== Strategy.RULES}
        {@render numberField(
          `${prefix}-p1`,
          t.streamer_predictions_percentage(),
          PredictionOption.PERCENTAGE,
          "percentage",
          limits.bet_percentage_min,
          limits.bet_percentage_max,
          undefined,
        )}
      {/if}
      {@render numberField(
        `${prefix}-p2`,
        t.streamer_predictions_max(),
        PredictionOption.MAX_POINTS,
        "max_points",
        limits.bet_points_min,
        limits.bet_points_max,
        undefined,
      )}
      <div class={fieldsBeforeMinimum && timing === BetTiming.AT_OPEN ? "col-span-2" : undefined}>
        {@render numberField(
          `${prefix}-p3`,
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
          `${prefix}-p4`,
          t.streamer_predictions_delay(),
          PredictionOption.DELAY_SECONDS,
          "delay_seconds",
          limits.bet_delay_seconds_min,
          limits.bet_delay_seconds_max,
          undefined,
        )}
      {/if}
      {#if timing === BetTiming.WHEN_READY || timing === null}
        <div class={fieldsBeforeMinimum ? undefined : "col-span-2"}>
          {@render numberField(
            `${prefix}-elapsed`,
            t.streamer_min_elapsed(),
            PredictionOption.MIN_ELAPSED,
            "min_elapsed_seconds",
            0,
            limits.bet_elapsed_seconds_max,
            undefined,
          )}
        </div>
      {/if}
      {#if timing === BetTiming.PERCENT || timing === null}
        <div class={timing === null ? "col-span-2" : undefined}>
          {@render numberField(
            `${prefix}-p5`,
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
    {#if strategy === null || strategy === Strategy.SMART}
      {@render numberField(
        `${prefix}-gap`,
        t.streamer_predictions_gap(),
        PredictionOption.PERCENTAGE_GAP,
        "percentage_gap",
        limits.bet_gap_percent_min,
        limits.bet_gap_percent_max,
        t.streamer_predictions_gap_hint(),
      )}
    {/if}
    {#if strategy === null || strategy === Strategy.SMART || strategy === Strategy.RULES}
      {@render numberField(
        `${prefix}-min-bettors`,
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
        checked={filtered}
        disabled={false}
        mark={markOf(PredictionOption.FILTER)}
        onchange={(value) =>
          change(PredictionOption.FILTER, () =>
            switchValue(predictions, "filter", value, { ...FILTER }),
          )}
      />
      <SwitchedPart on={filtered} class="grid grid-cols-[2fr_1fr_1fr] gap-3">
        <FormField id="{prefix}-filter-by" label={t.streamer_predictions_filter_by()}>
          <Select
            id="{prefix}-filter-by"
            value={shown(PredictionOption.FILTER_BY, filter.by)}
            options={filterByOptions}
            label={t.streamer_predictions_filter_by()}
            placeholder={markOf(PredictionOption.FILTER_BY)}
            align={MenuAlign.LEFT}
            onchange={(by) =>
              change(PredictionOption.FILTER_BY, () => (predictions.filter = { ...filter, by }))}
          />
        </FormField>
        <FormField id="{prefix}-filter-op" label={t.streamer_predictions_filter_op()}>
          <Select
            id="{prefix}-filter-op"
            value={shown(PredictionOption.FILTER_OP, filter.op)}
            options={filterOpOptions}
            label={t.streamer_predictions_filter_op()}
            placeholder={markOf(PredictionOption.FILTER_OP)}
            align={MenuAlign.LEFT}
            onchange={(op) =>
              change(PredictionOption.FILTER_OP, () => (predictions.filter = { ...filter, op }))}
          />
        </FormField>
        <FormField id="{prefix}-filter-value" label={t.streamer_predictions_filter_value()}>
          <Input
            id="{prefix}-filter-value"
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
              change(
                PredictionOption.FILTER_VALUE,
                () => (predictions.filter = { ...filter, value }),
              );
            }}
          />
        </FormField>
      </SwitchedPart>
    </div>
    <FormField
      id="{prefix}-title-filter"
      label={t.streamer_title_filter()}
      hint={t.streamer_title_filter_hint()}
    >
      <Input
        id="{prefix}-title-filter"
        maxlength={limits.bet_title_max_length}
        value={shown(PredictionOption.TITLE_FILTER, predictions.title_filter) ?? ""}
        placeholder={markOf(PredictionOption.TITLE_FILTER)}
        oninput={(event) =>
          change(
            PredictionOption.TITLE_FILTER,
            () => (predictions.title_filter = event.currentTarget.value),
          )}
      />
    </FormField>
    <div class="flex flex-col">
      <Setting
        title={t.streamer_min_odds()}
        description={t.streamer_min_odds_hint()}
        checked={minOddsOn}
        disabled={false}
        mark={markOf(PredictionOption.MIN_ODDS)}
        onchange={(on) =>
          change(PredictionOption.MIN_ODDS, () =>
            switchValue(predictions, "min_odds", on, minOddsDefault),
          )}
      />
      <SwitchedPart on={minOddsOn}>
        <FormField id="{prefix}-min-odds" label={t.streamer_min_odds_value()}>
          <Input
            id="{prefix}-min-odds"
            type="number"
            min={minOddsFloor}
            max={limits.bet_min_odds_max}
            step="any"
            value={shown(PredictionOption.MIN_ODDS, predictions.min_odds ?? minOddsDefault) ?? ""}
            onchange={(event) => setMinOdds(event.currentTarget)}
          />
        </FormField>
      </SwitchedPart>
      {#if !virtual}
        <Setting
          title={t.streamer_loss_limit()}
          description={t.streamer_loss_limit_hint()}
          checked={limited}
          disabled={false}
          mark={markOf(PredictionOption.LOSS_LIMIT)}
          onchange={(on) =>
            change(PredictionOption.LOSS_LIMIT, () =>
              switchValue(predictions, "loss_limit", on, limits.bet_loss_limit_default),
            )}
        />
        <SwitchedPart on={limited} class="flex flex-col gap-3 pb-3">
          {#if stopped && login && limited}<BettingStopped {login} {...stopped} />{/if}
          <FormField
            id="{prefix}-loss-limit"
            label={t.streamer_loss_limit_value()}
            hint={limited && lost !== undefined && !stopped
              ? t.bet_loss_so_far({
                  lost: points(lost, login),
                  limit: points(lossLimit, login),
                })
              : undefined}
          >
            <Input
              id="{prefix}-loss-limit"
              type="number"
              min={limits.bet_loss_limit_min}
              max={U32_MAX}
              value={shown(PredictionOption.LOSS_LIMIT, lossLimit) ?? ""}
              onchange={(event) => {
                const value = boundNumberInput(
                  event.currentTarget,
                  limits.bet_loss_limit_min,
                  U32_MAX,
                );

                change(PredictionOption.LOSS_LIMIT, () => (predictions.loss_limit = value));
              }}
            />
          </FormField>
        </SwitchedPart>
      {/if}
    </div>
  </SwitchedPart>
</div>
