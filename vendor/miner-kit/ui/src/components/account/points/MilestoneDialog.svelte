<script lang="ts">
  import { untrack } from "svelte";
  import { Input } from "$lib/components/ui/input";
  import type { ChannelType } from "../../../lib/bindings/ChannelType";
  import { sameValue } from "../../../lib/compare.utils";
  import { MilestoneAction } from "../../../lib/bindings/MilestoneAction";
  import type { MilestoneKind } from "../../../lib/bindings/MilestoneKind";
  import type { MilestoneType } from "../../../lib/bindings/MilestoneType";
  import type { StreamerSettingsType } from "../../../lib/bindings/StreamerSettingsType";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { boundNumberInput } from "../../../lib/input.utils";
  import {
    MILESTONE_ACTIONS,
    MILESTONE_DEFAULT_ACTION,
    MILESTONE_DEFAULT_VALUE,
    milestoneKinds,
    MILESTONE_PROBLEM_TEXTS,
    milestoneMax,
    milestoneProblem,
  } from "../../../lib/points/milestones.utils";
  import { PLATFORM_MILESTONE_KINDS } from "../../../platform/points";
  import { coreLimits } from "../../../lib/state/limits";
  import Dialog from "../../ui/Dialog.svelte";
  import FormField from "../../ui/FormField.svelte";
  import RichText from "../../ui/RichText.svelte";
  import Segmented from "../../ui/Segmented.svelte";
  import Select from "../../ui/Select.svelte";
  import Setting from "../../ui/Setting.svelte";
  import TextButton from "../../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../../ui/button.constants";
  import { MenuAlign } from "../../ui/menu.constants";
  import { IconName } from "../../../lib/icons.constants";

  // ! `editing`: the streamer and milestone opened for a change; null to add one. `preset`: the
  // channel a new one is for, opened from its row.
  type MilestoneDialogPropsType = {
    open: boolean;
    streamers: StreamerSettingsType[];
    channelOf: (login: string) => ChannelType | undefined;
    editing: { login: string; milestone: MilestoneType } | null;
    preset?: string | null;
    onsave: (login: string, milestone: MilestoneType, replacing: MilestoneType | null) => void;
    onclose: () => void;
  };

  let {
    open,
    streamers,
    channelOf,
    editing,
    preset = null,
    onsave,
    onclose,
  }: MilestoneDialogPropsType = $props();

  const limits = $derived(coreLimits());

  const kinds = milestoneKinds();

  let login = $state("");
  let draft = $state<MilestoneType>({
    kind: kinds[0],
    value: 1,
    action: MILESTONE_DEFAULT_ACTION,
    notify: true,
  });
  let tried = $state(false);
  const form = $derived({ login, draft });
  let opened = $state<typeof form | null>(null);
  const dirty = $derived(!sameValue(form, opened));

  // ! Filled once as the dialog opens: a snapshot pushed while it is open keeps what the user chose.
  $effect.pre(() => {
    if (!open) {
      return;
    }

    untrack(() => {
      login = editing?.login ?? preset ?? streamers[0]?.login ?? "";
      draft = editing
        ? { ...editing.milestone }
        : {
            kind: kinds[0],
            value: MILESTONE_DEFAULT_VALUE,
            action: MILESTONE_DEFAULT_ACTION,
            notify: true,
          };
      tried = false;
      opened = $state.snapshot(form);
    });
  });

  const streamer = $derived(streamers.find((item) => item.login === login));
  const problem = $derived(
    streamer ? milestoneProblem(streamer.milestones, draft, editing?.milestone ?? null) : null,
  );

  const streamerOptions = $derived(
    streamers.map((item) => {
      const channel = channelOf(item.login);

      return {
        value: item.login,
        label: channel?.display_name ?? item.login,
        image: channel?.avatar_url,
      };
    }),
  );

  const setKind = (kind: MilestoneKind): void => {
    draft.kind = kind;
    draft.value = Math.min(draft.value, milestoneMax(kind, limits));
  };

  const save = (): void => {
    tried = true;

    if (!streamer || problem) {
      return;
    }

    onsave(streamer.login, { ...draft }, editing?.milestone ?? null);
  };
</script>

<Dialog
  {open}
  title={t.milestones_edit_title()}
  wide={false}
  dismissible={true}
  {dirty}
  busy={false}
  closeLabel={t.common_close()}
  {onclose}
>
  <div class="flex flex-col gap-4">
    {#if !editing}
      <FormField id="milestone-streamer" label={t.milestone_streamer()}>
        <Select
          searchable={true}
          id="milestone-streamer"
          value={login}
          options={streamerOptions}
          label={t.milestone_streamer()}
          align={MenuAlign.LEFT}
          channelShape={true}
          onchange={(next) => (login = next)}
        />
      </FormField>
    {/if}
    {#if kinds.length > 1}
      <FormField id="milestone-goal" label={t.milestone_goal()}>
        <Segmented
          value={draft.kind}
          label={t.milestone_goal()}
          onchange={setKind}
          options={kinds.map((kind) => ({
            value: kind,
            label: PLATFORM_MILESTONE_KINDS[kind].label(),
            icon: PLATFORM_MILESTONE_KINDS[kind].icon,
          }))}
        />
      </FormField>
    {/if}
    <FormField id="milestone-value" label={t.milestone_target()}>
      <Input
        id="milestone-value"
        type="number"
        min={1}
        max={milestoneMax(draft.kind, limits)}
        value={draft.value}
        onchange={(event) =>
          (draft.value = boundNumberInput(
            event.currentTarget,
            1,
            milestoneMax(draft.kind, limits),
          ))}
      />
    </FormField>
    <FormField id="milestone-action" label={t.milestone_action()}>
      <Select
        id="milestone-action"
        value={draft.action}
        options={Object.values(MilestoneAction).map((action) => ({
          value: action,
          label: MILESTONE_ACTIONS[action].label(),
          description: MILESTONE_ACTIONS[action].description(),
        }))}
        label={t.milestone_action()}
        align={MenuAlign.LEFT}
        onchange={(next) => (draft.action = next)}
      />
    </FormField>
    <div>
      <Setting
        title={t.milestone_notify()}
        description={t.milestone_notify_hint()}
        checked={draft.notify}
        disabled={false}
        onchange={(value) => (draft.notify = value)}
      />
    </div>
    {#if tried && problem}
      <p class="text-hint text-destructive" role="alert">
        <RichText text={MILESTONE_PROBLEM_TEXTS[problem]()} />
      </p>
    {/if}
  </div>
  {#snippet footer()}
    <TextButton
      label={t.common_cancel()}
      icon={IconName.X}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={false}
      onclick={onclose}
    />
    <TextButton
      label={t.common_save()}
      icon={IconName.CHECK}
      variant={ButtonVariant.PRIMARY}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={!streamer}
      onclick={save}
    />
  {/snippet}
</Dialog>
