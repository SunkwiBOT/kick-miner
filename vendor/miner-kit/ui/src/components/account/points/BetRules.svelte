<script lang="ts">
  import { tick } from "svelte";

  import type { BetRuleType } from "../../../lib/bindings/BetRuleType";
  import { RuleShare } from "../../../lib/bindings/RuleShare";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { IconName } from "../../../lib/icons.constants";
  import { boundNumberInput } from "../../../lib/input.utils";
  import {
    BET_RULE_SHARE_MAX,
    BET_RULES_EXAMPLE,
    readRules,
    rulesText,
  } from "../../../lib/points/bet-rules.utils";
  import { coreLimits } from "../../../lib/state/limits";
  import { strong } from "../../../lib/text.utils";
  import { Input } from "$lib/components/ui/input";
  import { Textarea } from "$lib/components/ui/textarea";
  import CopyButton from "../../ui/CopyButton.svelte";
  import FormField from "../../ui/FormField.svelte";
  import IconButton from "../../ui/IconButton.svelte";
  import Select from "../../ui/Select.svelte";
  import TextButton from "../../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../../ui/button.constants";
  import { MenuAlign } from "../../ui/menu.constants";
  import { CopyLayout } from "../../ui/ui.constants";

  type BetRulesPropsType = {
    id: string;
    rules: BetRuleType[];
    // ! Channels edited together hold different tables: said here, none of them shown.
    mark?: string;
    onchange: (rules: BetRuleType[]) => void;
  };

  let { id, rules, mark, onchange }: BetRulesPropsType = $props();

  const limits = $derived(coreLimits());
  const stakeMin = $derived(limits.bet_rule_stake_min_tenths / 10);

  // ! Each line keeps its own key through a move, so the focus follows it.
  let nextKey = 0;
  let list = $state<HTMLElement | null>(null);
  let keys = $state<number[]>([]);

  const keyed = $derived(rules.map((rule, index) => ({ rule, key: keys[index] ?? index })));

  const update = (next: BetRuleType[], nextKeys: number[]): void => {
    keys = nextKeys;
    onchange(next);
  };

  const ownKeys = (): number[] => {
    const kept = keyed.map(({ key }) => key);

    nextKey = Math.max(nextKey, ...kept.map((key) => key + 1), 0);

    return kept;
  };

  const WHEN_OPTIONS = [
    { value: RuleShare.AT_MOST, label: "≤" },
    { value: RuleShare.AT_LEAST, label: "≥" },
  ];

  let pasting = $state(false);
  let pasted = $state("");

  const read = $derived(readRules(pasted, limits));

  const problem = $derived.by(() => {
    if (read.problem !== null) {
      return t.bet_rules_paste_error({
        line: strong(read.problem),
        minimum: strong(limits.bet_stake_min),
      });
    }

    return read.rules.length > limits.bet_rules_max
      ? t.bet_rules_paste_too_many({
          count: strong(read.rules.length),
          maximum: strong(limits.bet_rules_max),
        })
      : undefined;
  });

  const change = (index: number, patch: Partial<BetRuleType>): void =>
    onchange(rules.map((rule, at) => (at === index ? { ...rule, ...patch } : rule)));

  const move = (index: number, step: number): void => {
    const next = [...rules];
    const nextKeys = ownKeys();
    const [rule] = next.splice(index, 1);
    const [key] = nextKeys.splice(index, 1);

    if (rule && key !== undefined) {
      next.splice(index + step, 0, rule);
      nextKeys.splice(index + step, 0, key);
      update(next, nextKeys);
      void refocus(key, step);
    }
  };

  // ! A moved element loses the focus, and at either end its button is off: the other one takes it.
  const refocus = async (key: number, step: number): Promise<void> => {
    await tick();

    const buttons = [
      ...(list?.querySelectorAll<HTMLButtonElement>(`[data-rule-moves="${key}"] button`) ?? []),
    ];

    (step > 0 ? buttons.reverse() : buttons).find((button) => !button.disabled)?.focus();
  };

  const add = (): void => {
    const kept = ownKeys();

    update([...rules, { when: RuleShare.AT_MOST, share: 10, stake: 1 }], [...kept, nextKey]);
  };

  const optional = (input: HTMLInputElement, min: number, max: number): number | undefined =>
    input.value.trim() === "" ? undefined : boundNumberInput(input, min, max);

  const useText = (): void => {
    update(read.rules, []);
    pasting = false;
    pasted = "";
  };
</script>

<section
  class="@container flex flex-col gap-3"
  aria-label={t.bet_rules_title()}
  data-bet-rules
  bind:this={list}
>
  <div class="flex flex-col gap-0.5">
    <h4 class="text-sm font-medium">{t.bet_rules_title()}</h4>
    <p class="text-hint text-muted-foreground">
      {mark ?? (rules.length === 0 ? t.bet_rules_empty() : t.bet_rules_hint())}
    </p>
    <p class="text-hint text-muted-foreground">{t.bet_rules_sides()}</p>
  </div>
  {#if rules.length > 0}
    <ol class="flex flex-col gap-2">
      {#each keyed as { rule, key }, index (key)}
        {@const field = `${id}-rule-${index}`}
        <li
          class="flex flex-col gap-2.5 rounded-lg border p-3"
          aria-label={t.bet_rule_line({ line: index + 1 })}
          data-bet-rule={index + 1}
        >
          <div class="flex items-end gap-2">
            <span class="min-w-0 flex-1">
              <FormField id="{field}-share" label={t.bet_rule_when()}>
                <span class="flex items-center gap-2">
                  <span class="w-18 shrink-0">
                    <Select
                      value={rule.when}
                      options={WHEN_OPTIONS}
                      label={t.bet_rule_when()}
                      align={MenuAlign.LEFT}
                      onchange={(when) => change(index, { when })}
                    />
                  </span>
                  <Input
                    id="{field}-share"
                    type="number"
                    min={0}
                    max={BET_RULE_SHARE_MAX}
                    step="any"
                    value={rule.share}
                    onchange={(event) =>
                      change(index, {
                        share: boundNumberInput(event.currentTarget, 0, BET_RULE_SHARE_MAX, 1),
                      })}
                  />
                  <span class="text-sm text-muted-foreground" aria-hidden="true">%</span>
                </span>
              </FormField>
            </span>
            <span class="flex h-8 shrink-0 items-center">
              <span class="contents" data-rule-moves={key}>
                <IconButton
                  icon={IconName.ARROW_UP}
                  label={t.common_up()}
                  busy={false}
                  disabled={index === 0}
                  variant={ButtonVariant.GHOST}
                  size={ButtonSize.SM}
                  onclick={() => move(index, -1)}
                />
                <IconButton
                  icon={IconName.ARROW_DOWN}
                  label={t.common_down()}
                  busy={false}
                  disabled={index === rules.length - 1}
                  variant={ButtonVariant.GHOST}
                  size={ButtonSize.SM}
                  onclick={() => move(index, 1)}
                />
              </span>
              <IconButton
                icon={IconName.TRASH}
                label={t.bet_rule_remove({ line: index + 1 })}
                busy={false}
                disabled={false}
                variant={ButtonVariant.DANGER_GHOST}
                size={ButtonSize.SM}
                onclick={() =>
                  update(
                    rules.filter((_, at) => at !== index),
                    ownKeys().filter((_, at) => at !== index),
                  )}
              />
            </span>
          </div>
          <div class="grid grid-cols-2 items-end gap-2 @sm:grid-cols-3">
            <FormField id="{field}-stake" label={t.bet_rule_stake()}>
              <Input
                id="{field}-stake"
                type="number"
                min={stakeMin}
                max={limits.bet_rule_stake_max}
                step="any"
                value={rule.stake}
                onchange={(event) =>
                  change(index, {
                    stake: boundNumberInput(
                      event.currentTarget,
                      stakeMin,
                      limits.bet_rule_stake_max,
                      1,
                    ),
                  })}
              />
            </FormField>
            <FormField id="{field}-max" label={t.bet_rule_max()}>
              <Input
                id="{field}-max"
                type="number"
                min={limits.bet_stake_min}
                max={limits.bet_points_max}
                value={rule.max_points ?? ""}
                placeholder={t.bet_rule_optional()}
                onchange={(event) =>
                  change(index, {
                    max_points: optional(
                      event.currentTarget,
                      limits.bet_stake_min,
                      limits.bet_points_max,
                    ),
                  })}
              />
            </FormField>
            <FormField id="{field}-chance" label={t.bet_rule_chance()}>
              <Input
                id="{field}-chance"
                type="number"
                min={limits.bet_rule_chance_min}
                max={limits.bet_rule_chance_max}
                value={rule.chance ?? ""}
                placeholder={t.bet_rule_always()}
                onchange={(event) =>
                  change(index, {
                    chance: optional(
                      event.currentTarget,
                      limits.bet_rule_chance_min,
                      limits.bet_rule_chance_max,
                    ),
                  })}
              />
            </FormField>
          </div>
        </li>
      {/each}
    </ol>
    <p class="text-hint text-muted-foreground">{t.bet_rule_chance_hint()}</p>
  {/if}
  <div class="flex flex-wrap items-center gap-2">
    <TextButton
      label={t.bet_rule_add()}
      icon={IconName.PLUS}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.SM}
      type={ButtonType.BUTTON}
      disabled={rules.length >= limits.bet_rules_max}
      onclick={add}
    />
    {#if rules.length > 0}
      <CopyButton
        text={() => rulesText(rules)}
        label={t.bet_rules_copy()}
        copiedLabel={t.bet_rules_copied()}
        layout={CopyLayout.LABELLED}
        size={ButtonSize.SM}
      />
    {/if}
    <TextButton
      label={t.bet_rules_paste()}
      icon={IconName.IMPORT}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.SM}
      type={ButtonType.BUTTON}
      disabled={false}
      onclick={() => (pasting = !pasting)}
    />
  </div>
  {#if pasting}
    <div class="flex flex-col gap-2 rounded-lg border bg-muted/35 p-3" data-bet-rules-paste>
      <FormField
        id="{id}-rules-text"
        label={t.bet_rules_paste_label()}
        hint={t.bet_rules_paste_hint({ example: strong(BET_RULES_EXAMPLE) })}
        error={problem}
      >
        <Textarea id="{id}-rules-text" rows={4} class="font-mono" bind:value={pasted} />
      </FormField>
      <span>
        <TextButton
          label={t.bet_rules_paste_apply()}
          icon={IconName.CHECK}
          variant={ButtonVariant.PRIMARY}
          size={ButtonSize.SM}
          type={ButtonType.BUTTON}
          disabled={read.rules.length === 0 || problem !== undefined}
          onclick={useText}
        />
      </span>
    </div>
  {/if}
</section>
