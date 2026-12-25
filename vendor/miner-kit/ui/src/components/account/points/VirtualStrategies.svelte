<script lang="ts">
  import { SvelteSet } from "svelte/reactivity";

  import type { StreamerSettingsType } from "../../../lib/bindings/StreamerSettingsType";
  import type { VirtualResultType } from "../../../lib/bindings/VirtualResultType";
  import type { VirtualStrategyType } from "../../../lib/bindings/VirtualStrategyType";
  import { CommandName } from "../../../lib/bindings/CommandName";
  import { formatPercent, number } from "../../../lib/format.utils";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { IconName } from "../../../lib/icons.constants";
  import { noBetReason } from "../../../lib/events/event-text.utils";
  import { randomId } from "../../../lib/ids.utils";
  import { boundNumberInput } from "../../../lib/input.utils";
  import { coreLimits } from "../../../lib/state/limits";
  import { run } from "../../../lib/state/session";
  import { nameText, pointsText, strong } from "../../../lib/text.utils";
  import { Input } from "$lib/components/ui/input";
  import Badge from "../../ui/Badge.svelte";
  import ConfirmDialog from "../../ui/ConfirmDialog.svelte";
  import FormField from "../../ui/FormField.svelte";
  import Icon from "../../ui/Icon.svelte";
  import IconButton from "../../ui/IconButton.svelte";
  import InfoTip from "../../ui/InfoTip.svelte";
  import Notice from "../../ui/Notice.svelte";
  import TextButton from "../../ui/TextButton.svelte";
  import RichText from "../../ui/RichText.svelte";
  import Tip from "../../ui/Tip.svelte";
  import Toggle from "../../ui/Toggle.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../../ui/button.constants";
  import { EMPTY_VALUE, NoticeTone } from "../../ui/ui.constants";
  import { BadgeMeaning } from "../../../lib/badge-meanings.constants";
  import PredictionOptions from "./PredictionOptions.svelte";

  // ! Other settings tried on the channel's real predictions with points that do not exist, side by
  // side. Saved with the channel; only « Start again » acts at once, on what is already saved.
  type VirtualStrategiesPropsType = {
    accountId: string;
    streamer: StreamerSettingsType;
    results: VirtualResultType[];
  };

  let { accountId, streamer = $bindable(), results }: VirtualStrategiesPropsType = $props();

  const limits = $derived(coreLimits());
  const strategies = $derived(streamer.virtual_strategies);

  const open = new SvelteSet<string>();
  let restarting = $state<VirtualStrategyType | null>(null);
  let removing = $state<VirtualStrategyType | null>(null);
  let busy = $state(false);

  const add = (): void => {
    const id = randomId();

    streamer.virtual_strategies.push({
      id,
      name: t.virtual_default_name({ number: strategies.length + 1 }),
      balance: limits.virtual_balance_default,
      predictions: {
        ...$state.snapshot(streamer.predictions),
        enabled: true,
        // ! The real balance's minimum means nothing to a virtual one.
        min_points: limits.bet_points_min,
        loss_limit: undefined,
        loss_limit_enabled: undefined,
      },
    });
    open.add(id);
  };

  const remove = (id: string): void => {
    streamer.virtual_strategies = strategies.filter((one) => one.id !== id);
  };

  const toggle = (id: string): void => {
    if (!open.delete(id)) {
      open.add(id);
    }
  };

  const restart = async (): Promise<void> => {
    if (!restarting) {
      return;
    }

    busy = true;
    await run({
      command: CommandName.RESTART_VIRTUAL_STRATEGY,
      account_id: accountId,
      login: streamer.login,
      strategy_id: restarting.id,
    });
    busy = false;
    restarting = null;
  };

  const signed = (value: number): string => (value > 0 ? `+${number(value)}` : number(value));

  // ! Before a first settled bet there is no rate to tell.
  const rate = (part: number, whole: number): string =>
    whole > 0 ? formatPercent((part * 100) / whole) : EMPTY_VALUE;

  type FigureType = { label: string; value: string; hint?: string; tone?: string };

  const amount = (value: string): string => pointsText(value, streamer.login);

  const figures = (result: VirtualResultType): FigureType[] => {
    const settled = result.won + result.lost;

    return [
      { label: t.virtual_balance(), value: amount(number(result.balance)) },
      {
        label: t.virtual_net(),
        value: amount(signed(result.net)),
        tone:
          result.net > 0
            ? "text-success-emphasis"
            : result.net < 0
              ? "text-destructive"
              : undefined,
      },
      {
        label: t.virtual_roi(),
        value: strong(rate(result.net, result.staked)),
        hint: t.virtual_roi_hint(),
      },
      {
        label: t.virtual_win_rate(),
        value: strong(rate(result.won, settled)),
      },
      {
        label: t.virtual_drawdown(),
        value:
          result.drawdown > 0
            ? `${amount(number(-result.drawdown))} ${strong(`(${formatPercent(result.drawdown_percent)})`)}`
            : amount(number(0)),
        hint: t.virtual_drawdown_hint(),
      },
      { label: t.virtual_bets(), value: strong(number(result.bets)) },
    ];
  };
</script>

<section
  class="flex flex-col gap-3 border-t pt-4"
  aria-label={t.virtual_title()}
  data-virtual-strategies
>
  <div class="flex flex-wrap items-start justify-between gap-x-4 gap-y-2">
    <div class="flex min-w-0 flex-col gap-0.5">
      <h3 class="text-sm font-semibold">{t.virtual_title()}</h3>
      <p class="text-hint text-muted-foreground">{t.virtual_hint()}</p>
    </div>
    <TextButton
      label={t.virtual_add()}
      icon={IconName.PLUS}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.SM}
      type={ButtonType.BUTTON}
      disabled={strategies.length >= limits.virtual_strategies_max}
      onclick={add}
    />
  </div>
  {#if strategies.length > 0}
    <Notice tone={NoticeTone.INFO} text={t.virtual_safe()} />
  {/if}
  {#each strategies as strategy, index (strategy.id)}
    {@const shown = open.has(strategy.id)}
    {@const result = results.find((one) => one.strategy_id === strategy.id)}
    {@const id = `virtual-${strategy.id}`}
    <div class="flex flex-col rounded-lg border" data-virtual-strategy={strategy.name}>
      <div class="flex items-center gap-2 p-3">
        <button
          class="flex min-w-0 flex-1 cursor-pointer items-center gap-2 text-left text-sm font-semibold"
          type="button"
          aria-expanded={shown}
          aria-controls={id}
          onclick={() => toggle(strategy.id)}
        >
          <Icon
            name={IconName.RIGHT}
            size={16}
            class={shown ? "rotate-90 transition-transform" : "transition-transform"}
          />
          <Tip text={nameText(strategy.name)} whenCut={true}>
            {#snippet children(props)}
              <span {...props} class="min-w-0 truncate">{strategy.name}</span>
            {/snippet}
          </Tip>
          {#if !result}<Badge text={t.virtual_unsaved()} meaning={BadgeMeaning.PENDING} />{/if}
        </button>
        <span class="flex shrink-0 items-center gap-1.5">
          <Toggle
            checked={strategy.predictions.enabled}
            disabled={false}
            label={t.virtual_enabled()}
            onchange={(on) => (strategy.predictions.enabled = on)}
          />
          {#if result}
            <IconButton
              icon={IconName.UNDO}
              label={t.virtual_restart()}
              busy={false}
              disabled={result.bets === 0}
              reason={result.bets === 0 ? t.virtual_no_bet() : undefined}
              variant={ButtonVariant.GHOST}
              size={ButtonSize.SM}
              onclick={() => (restarting = strategy)}
            />
          {/if}
          <IconButton
            icon={IconName.TRASH}
            label={t.confirm_remove()}
            busy={false}
            disabled={false}
            variant={ButtonVariant.DANGER_GHOST}
            size={ButtonSize.SM}
            onclick={() => {
              if (result && result.bets > 0) {
                removing = strategy;
              } else {
                remove(strategy.id);
              }
            }}
          />
        </span>
      </div>
      {#if result}
        <dl
          class="grid grid-cols-2 gap-x-4 gap-y-2 border-t px-3 py-2.5 @md:grid-cols-3"
          data-virtual-result
        >
          {#each figures(result) as figure (figure.label)}
            <div class="flex min-w-0 flex-col">
              <dt class="flex min-h-5 items-center gap-1 text-xs text-muted-foreground">
                {figure.label}
                {#if figure.hint}<InfoTip title={figure.label} text={figure.hint} />{/if}
              </dt>
              <dd class={["text-sm tabular-nums", figure.tone]}>
                <RichText text={figure.value} />
              </dd>
            </div>
          {/each}
        </dl>
        {@const reason = result.last_skip && noBetReason(result.last_skip, streamer.login)}
        {#if reason && strategy.predictions.enabled}
          <p class="border-t px-3 py-2 text-hint text-muted-foreground" data-virtual-reason>
            <RichText text={t.virtual_last_skip({ reason })} />
          </p>
        {/if}
      {/if}
      {#if shown}
        <div class="flex flex-col gap-4 border-t p-3" {id}>
          <div class="grid gap-3 @md:grid-cols-2">
            <FormField id="{id}-name" label={t.virtual_name()}>
              <Input
                id="{id}-name"
                maxlength={limits.virtual_name_max_length}
                bind:value={strategy.name}
                onblur={() => {
                  if (strategy.name.trim() === "") {
                    strategy.name = t.virtual_default_name({ number: index + 1 });
                  }
                }}
              />
            </FormField>
            <FormField id="{id}-start" label={t.virtual_start()}>
              <Input
                id="{id}-start"
                type="number"
                min={limits.virtual_balance_min}
                max={limits.virtual_balance_max}
                value={strategy.balance}
                onchange={(event) =>
                  (strategy.balance = boundNumberInput(
                    event.currentTarget,
                    limits.virtual_balance_min,
                    limits.virtual_balance_max,
                  ))}
              />
            </FormField>
          </div>
          <PredictionOptions bind:predictions={strategy.predictions} virtual={true} {id} />
        </div>
      {/if}
    </div>
  {/each}
</section>

<ConfirmDialog
  open={restarting !== null}
  title={t.virtual_restart_title()}
  text={t.virtual_restart_text({ name: strong(restarting?.name ?? "") })}
  confirmLabel={t.virtual_restart()}
  busyLabel={t.virtual_restarting()}
  confirmIcon={IconName.UNDO}
  confirmVariant={ButtonVariant.PRIMARY}
  {busy}
  onconfirm={() => void restart()}
  oncancel={() => (restarting = null)}
/>

<ConfirmDialog
  open={removing !== null}
  title={t.virtual_remove_title()}
  text={t.virtual_remove_text({ name: strong(removing?.name ?? "") })}
  confirmLabel={t.confirm_remove()}
  busyLabel={t.confirm_removing()}
  confirmIcon={IconName.TRASH}
  confirmVariant={ButtonVariant.DANGER}
  busy={false}
  onconfirm={() => {
    if (removing) {
      remove(removing.id);
    }

    removing = null;
  }}
  oncancel={() => (removing = null)}
/>
