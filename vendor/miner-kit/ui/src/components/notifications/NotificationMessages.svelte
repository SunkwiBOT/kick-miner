<script lang="ts">
  import { untrack } from "svelte";

  import { Input } from "$lib/components/ui/input";
  import { previewNotifications } from "../../lib/api/client";
  import type { GlobalSettingsType } from "../../lib/bindings/GlobalSettingsType";
  import { MilestoneStep } from "../../lib/bindings/MilestoneStep";
  import type { NotificationEventsType } from "../../lib/bindings/NotificationEventsType";
  import { NotificationMode } from "../../lib/bindings/NotificationMode";
  import type { NotificationPreviewEntryType } from "../../lib/bindings/NotificationPreviewEntryType";
  import type { NotificationPreviewRequestType } from "../../lib/bindings/NotificationPreviewRequestType";
  import { NotificationTarget } from "../../lib/bindings/NotificationTarget";
  import type { SnapshotType } from "../../lib/bindings/SnapshotType";
  import { sameValue } from "../../lib/compare.utils";
  import type { ErrorApiMessage } from "../../lib/bindings/ErrorApiMessage";
  import { describeCode, isLogged, toApiError } from "../../lib/errors/errors.utils";
  import { Language } from "../../lib/i18n/i18n.constants";
  import { languageOptions, locale, t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import {
    MENTION_SHOWN_EXAMPLE,
    MENTION_TYPED_EXAMPLE,
    MILESTONES_EXAMPLE,
    PREVIEW_DEBOUNCE_MS,
    PREVIEW_ROTATION_MS,
  } from "../../lib/notifications/preview.constants";
  import { notificationSamples, parseMilestones } from "../../lib/notifications/preview.utils";
  import { campaignOf } from "../../lib/catalogue/catalogue.svelte";
  import { serializeTemplate, templateDoc } from "../../lib/notifications/template-doc.utils";
  import { withoutTemplate, withTemplate } from "../../lib/notifications/templates.utils";
  import { coreLimits } from "../../lib/state/limits";
  import { notificationAppLanguage, perViewer } from "../../lib/state/preferences.svelte";
  import { code, strong } from "../../lib/text.utils";
  import ChoiceCards from "../ui/ChoiceCards.svelte";
  import FormField from "../ui/FormField.svelte";
  import ErrorLogsLink from "../ui/ErrorLogsLink.svelte";
  import Notice from "../ui/Notice.svelte";
  import Segmented from "../ui/Segmented.svelte";
  import Select from "../ui/Select.svelte";
  import RichText from "../ui/RichText.svelte";
  import Setting from "../ui/Setting.svelte";
  import SwitchedPart from "../ui/SwitchedPart.svelte";
  import { MenuAlign } from "../ui/menu.constants";
  import { NoticeTone } from "../ui/ui.constants";
  import { NOTIFY_LABELS } from "../settings/settings.utils";
  import DiscordPreview from "./DiscordPreview.svelte";
  import EmojiHelpDialog from "./EmojiHelpDialog.svelte";
  import TelegramPreview from "./TelegramPreview.svelte";
  import { templateProblemText, variableLabel } from "./notifications.utils";
  import IconButton from "../ui/IconButton.svelte";
  import { ButtonSize, ButtonVariant } from "../ui/button.constants";
  import { ActivityPace, startActivityTimer } from "../../lib/state/activity.svelte";
  import { BadgeMeaning } from "../../lib/badge-meanings.constants";
  import { SECOND_MS } from "../../lib/time/time.constants";

  type NotificationMessagesPropsType = {
    snapshot: SnapshotType;
    draft: GlobalSettingsType;
    invalid: boolean;
    // ! The channel the block sits under (Discord once it is on, else Telegram): its preview
    // opens on it.
    shown: NotificationTarget;
  };

  let {
    snapshot,
    draft = $bindable(),
    invalid = $bindable(),
    shown,
  }: NotificationMessagesPropsType = $props();

  const PREVIEW_PANEL = "notification-preview";
  const ROTATION_SECONDS = PREVIEW_ROTATION_MS / SECOND_MS;

  let entries = $state<NotificationPreviewEntryType[]>([]);
  let failure = $state<ErrorApiMessage | null>(null);
  let chosen = $state<string | null>(null);
  let target = $state<NotificationTarget>(untrack(() => shown));
  let editor = $state<{ insertVariable: (name: string) => void } | null>(null);
  let milestonesText = $state(draft.notifications.drop_milestones.custom.join(", "));
  let frame = $state(0);
  let left = $state(ROTATION_SECONDS);
  let paused = $state(false);
  let emojiHelp = $state(false);
  let asked = 0;

  const format = $derived(draft.notifications.format);
  const limits = $derived(coreLimits());
  const event = $derived(chosen ?? entries[0]?.event ?? null);
  const entry = $derived(entries.find((item) => item.event === event) ?? null);
  const preview = $derived(entry ? (entry.previews[frame % entry.previews.length] ?? null) : null);
  const edited = $derived(entry !== null && Object.hasOwn(format.templates, entry.event));
  const template = $derived(entry ? (format.templates[entry.event] ?? entry.default_template) : "");
  const label = (key: string): string =>
    NOTIFY_LABELS[key as keyof NotificationEventsType]?.() ?? key;
  const milestonesValid = $derived(
    parseMilestones(milestonesText, limits.drop_milestones_max) !== null,
  );

  // ! The field follows the draft: a draft put back (Cancel) or replaced shows its own milestones
  // again, unless the text already reads as them.
  $effect(() => {
    const custom = draft.notifications.drop_milestones.custom;

    untrack(() => {
      const shown = parseMilestones(milestonesText, limits.drop_milestones_max);

      if (!sameValue(shown, custom)) {
        milestonesText = custom.join(", ");
      }
    });
  });

  // ! Shown milestones the draft cannot take hold the save: it would keep the last valid ones.
  $effect(() => {
    invalid = draft.notifications.drop_milestones.step === MilestoneStep.CUSTOM && !milestonesValid;
  });
  const languages = $derived(
    languageOptions().map((option) =>
      option.value === Language.AUTO
        ? { ...option, label: perViewer() ? t.notify_language_server() : t.notify_language_app() }
        : option,
    ),
  );

  // ! The notifications go out in their own language, else in the one the miner itself follows:
  // the preview asks for that same choice, `AUTO` included, and the miner resolves it as it sends.
  const language = $derived(
    draft.notifications.language === Language.AUTO
      ? notificationAppLanguage(draft)
      : draft.notifications.language,
  );

  // ! Read as text: a snapshot pushed with the same accounts, channels and drops, or a draft given
  // again unchanged, asks the miner nothing.
  const request = $derived(
    JSON.stringify({
      format: draft.notifications.format,
      language,
      identity: draft.notifications.discord.identity,
      samples: notificationSamples(snapshot, limits.notify_preview_samples_max, campaignOf),
    } satisfies NotificationPreviewRequestType),
  );

  $effect(() => {
    const asking = JSON.parse(request) as NotificationPreviewRequestType;
    const ask = ++asked;
    const timer = setTimeout(async () => {
      try {
        const answer = await previewNotifications(asking);

        if (ask === asked) {
          entries = answer;
          failure = null;
        }
      } catch (e: unknown) {
        if (ask === asked) {
          failure = toApiError(e).code;
        }
      }
    }, PREVIEW_DEBOUNCE_MS);

    return () => clearTimeout(timer);
  });

  // ! Always turning, as every animation of the app, until its pause button stops it: the seconds
  // left before the next sample show beside it, so nothing changes unannounced.
  $effect(() =>
    startActivityTimer(
      SECOND_MS,
      () => {
        if (paused || (entry?.previews.length ?? 0) < 2) {
          return;
        }

        if (left > 1) {
          left -= 1;
        } else {
          left = ROTATION_SECONDS;
          frame += 1;
        }
      },
      ActivityPace.MOTION,
    ),
  );

  const setTemplate = (key: string, text: string, fallback: string): void => {
    draft.notifications.format.templates = withTemplate(format.templates, key, text, fallback);
  };

  // ! The editor and Tiptap load with the custom format only: no other page carries them.
  const loadEditor = () => import("./TemplateEditor.svelte");

  const resetTemplate = (key: string): void => {
    draft.notifications.format.templates = withoutTemplate(format.templates, key);
  };

  const setMilestones = (text: string): void => {
    milestonesText = text;

    const parsed = parseMilestones(text, limits.drop_milestones_max);

    if (parsed) {
      draft.notifications.drop_milestones.custom = parsed;
    }
  };

  const eventBadge = (key: string, problem: boolean) => {
    if (problem) {
      return {
        text: t.notify_template_invalid_meta(),
        meaning: BadgeMeaning.ERROR,
        icon: IconName.ALERT,
      };
    }

    return format.mode === NotificationMode.CUSTOM && format.templates[key]
      ? {
          text: t.notify_template_custom_meta(),
          meaning: BadgeMeaning.CHANGED,
          icon: IconName.EDIT,
        }
      : undefined;
  };
</script>

<section class="flex min-w-0 flex-col border-t pt-3" data-message-format={shown}>
  <h3 class="pb-2 text-sm font-semibold">{t.notify_format()}</h3>
  <div class="grid gap-x-8 gap-y-5 @3xl:grid-cols-[minmax(0,2fr)_minmax(0,3fr)]">
    <div class="flex min-w-0 flex-col gap-4">
      <ChoiceCards
        value={format.mode}
        label={t.notify_format()}
        vertical={true}
        choices={[
          {
            value: NotificationMode.NORMAL,
            title: t.notify_mode_normal(),
            description: t.notify_mode_normal_hint(),
          },
          {
            value: NotificationMode.COMPACT,
            title: t.notify_mode_compact(),
            description: t.notify_mode_compact_hint(),
          },
          {
            value: NotificationMode.CUSTOM,
            title: t.notify_mode_custom(),
            description: t.notify_mode_custom_hint(),
          },
        ]}
        onchange={(mode) => (draft.notifications.format.mode = mode)}
      />
      <FormField id="n-language" label={t.settings_notifications_language()}>
        <Select
          id="n-language"
          value={draft.notifications.language}
          options={languages}
          label={t.settings_notifications_language()}
          align={MenuAlign.LEFT}
          onchange={(next) => (draft.notifications.language = next)}
        />
      </FormField>
      {#if format.mode !== NotificationMode.NORMAL}
        <div class="border-t">
          <Setting
            title={t.notify_show_image()}
            checked={format.show_image}
            disabled={false}
            onchange={(shown) => (draft.notifications.format.show_image = shown)}
          />
        </div>
      {/if}
      <SwitchedPart
        on={draft.notifications.events.drop_progress}
        class="flex flex-col gap-2 border-t pt-3"
      >
        <span class="text-sm font-medium">{t.notify_milestones()}</span>
        <Segmented
          value={draft.notifications.drop_milestones.step}
          label={t.notify_milestones()}
          options={[
            { value: MilestoneStep.EVERY5, label: t.notify_milestones_every5() },
            { value: MilestoneStep.EVERY25, label: t.notify_milestones_every25() },
            { value: MilestoneStep.CUSTOM, label: t.notify_milestones_custom() },
          ]}
          onchange={(step) => (draft.notifications.drop_milestones.step = step)}
        />
        {#if draft.notifications.drop_milestones.step === MilestoneStep.CUSTOM}
          <FormField
            id="n-milestones"
            label={t.notify_milestones_custom_label()}
            hint={t.notify_milestones_custom_hint({ example: code(MILESTONES_EXAMPLE) })}
            error={milestonesValid
              ? undefined
              : t.notify_milestones_invalid({ max: strong(limits.drop_milestones_max) })}
          >
            <Input
              id="n-milestones"
              inputmode="numeric"
              aria-invalid={!milestonesValid}
              value={milestonesText}
              oninput={(input: Event) =>
                setMilestones((input.currentTarget as HTMLInputElement).value)}
            />
          </FormField>
        {/if}
        <p class="text-hint text-muted-foreground">{t.notify_milestones_hint()}</p>
      </SwitchedPart>
    </div>
    <div class="flex min-w-0 flex-col gap-3">
      {#if event !== null}
        <FormField id="n-preview-event" label={t.notify_preview_event()}>
          <Select
            id="n-preview-event"
            value={event}
            label={t.notify_preview_event()}
            align={MenuAlign.LEFT}
            options={entries.map((item) => ({
              value: item.event,
              label: label(item.event),
              badge: eventBadge(item.event, item.problem !== undefined),
            }))}
            onchange={(key) => (chosen = key)}
          />
        </FormField>
      {/if}
      {#if format.mode === NotificationMode.CUSTOM && entry}
        {@const key = entry.event}
        {@const fallback = serializeTemplate(templateDoc(entry.default_template))}
        <FormField
          id="n-template"
          label={t.notify_template_label()}
          hint={t.notify_template_hint({ max: strong(limits.notify_template_max_chars) })}
          error={entry.problem ? templateProblemText(entry.problem) : undefined}
        >
          {#await loadEditor() then { default: TemplateEditor }}
            {#key key}
              <TemplateEditor
                bind:this={editor}
                id="n-template"
                value={template}
                variables={entry.variables}
                max={limits.notify_template_max_chars}
                invalid={entry.problem !== undefined}
                label={`${t.notify_template_label()} · ${label(key)}`}
                placeholder={t.notify_template_placeholder()}
                {edited}
                onchange={(text) => setTemplate(key, text, fallback)}
                onemoji={() => (emojiHelp = true)}
                onreset={() => resetTemplate(key)}
              />
            {/key}
          {/await}
        </FormField>
        <p class="text-hint text-muted-foreground">
          <RichText
            text={t.notify_mention_hint({
              typed: code(MENTION_TYPED_EXAMPLE),
              shown: code(MENTION_SHOWN_EXAMPLE),
            })}
          />
        </p>
        <!-- ! One searchable list instead of every variable laid out: the one picked goes in at
        the cursor. -->
        <FormField id="n-variables" label={t.notify_variables()} hint={t.notify_variables_hint()}>
          <Select
            id="n-variables"
            value={null}
            placeholder={t.notify_variable_insert()}
            label={t.notify_variables()}
            align={MenuAlign.LEFT}
            searchable={true}
            options={entry.variables.map((name) => ({
              value: name,
              label: `%${name}%`,
              description: variableLabel(name),
            }))}
            onchange={(name) => editor?.insertVariable(name)}
          />
        </FormField>
      {/if}
      {#if entry && preview}
        <div class="flex items-center gap-2">
          <Segmented
            value={target}
            label={t.notify_preview()}
            panel={PREVIEW_PANEL}
            options={[
              {
                value: NotificationTarget.DISCORD,
                label: t.settings_discord(),
                icon: IconName.DISCORD,
              },
              {
                value: NotificationTarget.TELEGRAM,
                label: t.settings_telegram(),
                icon: IconName.TELEGRAM,
              },
            ]}
            onchange={(next) => (target = next)}
          />
          {#if entry.previews.length > 1}
            <span class="ml-auto flex items-center gap-1">
              {#if !paused}
                <span
                  class="inline-flex min-w-5 justify-center text-xs font-semibold text-muted-foreground tabular-nums"
                  aria-label={t.notify_preview_next({ seconds: left })}
                  data-preview-countdown
                >
                  {left}
                </span>
              {/if}
              <IconButton
                icon={paused ? IconName.PLAY : IconName.PAUSE}
                label={paused ? t.action_resume() : t.action_pause()}
                busy={false}
                disabled={false}
                variant={ButtonVariant.GHOST}
                size={ButtonSize.SM}
                onclick={() => {
                  paused = !paused;
                  left = ROTATION_SECONDS;
                }}
              />
            </span>
          {/if}
        </div>
        <div
          id={PREVIEW_PANEL}
          role="tabpanel"
          tabindex="0"
          aria-label={t.notify_preview()}
          data-frame={frame % entry.previews.length}
        >
          {#if target === NotificationTarget.TELEGRAM}
            <TelegramPreview {preview} locale={locale.current} />
          {:else}
            <DiscordPreview {preview} locale={locale.current} />
          {/if}
        </div>
      {:else if failure}
        {#snippet logs()}<ErrorLogsLink accountId={null} />{/snippet}
        <Notice
          tone={NoticeTone.WARNING}
          text={t.notify_preview_failed({ error: describeCode(failure) })}
          after={isLogged(failure) ? logs : undefined}
        />
      {/if}
    </div>
  </div>
</section>

<EmojiHelpDialog open={emojiHelp} onclose={() => (emojiHelp = false)} />
