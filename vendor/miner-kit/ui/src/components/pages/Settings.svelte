<script lang="ts">
  import { logWarning } from "../../lib/errors/log.utils";
  import { untrack } from "svelte";

  import { fetchAutostart, setAutostart } from "../../lib/api/client";
  import { isTauri } from "../../lib/api/tauri";
  import { CommandName } from "../../lib/bindings/CommandName";
  import type { GlobalSettingsType } from "../../lib/bindings/GlobalSettingsType";
  import type { SnapshotType } from "../../lib/bindings/SnapshotType";
  import { sameValue } from "../../lib/compare.utils";
  import { describeError } from "../../lib/errors/errors.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { run } from "../../lib/state/session";
  import { ToastKind } from "../../lib/state/state.constants";
  import { AUTO_TIME_ZONE } from "../../lib/time/time.constants";
  import { deviceTimeZone } from "../../lib/time/time.svelte";
  import { saveGlobalSettings } from "../../lib/state/preferences.svelte";
  import { toast } from "../../lib/state/toasts";
  import SettingsAbout from "../settings/SettingsAbout.svelte";
  import SettingsCatalogue from "../settings/SettingsCatalogue.svelte";
  import SettingsDesktop from "../settings/SettingsDesktop.svelte";
  import SettingsAccount from "../settings/SettingsAccount.svelte";
  import SettingsFeedback from "../settings/SettingsFeedback.svelte";
  import SettingsGeneral from "../settings/SettingsGeneral.svelte";
  import SettingsLocalApi from "../settings/SettingsLocalApi.svelte";
  import SettingsNotifications from "../settings/SettingsNotifications.svelte";
  import SettingsProxy from "../settings/SettingsProxy.svelte";
  import SettingsRemoteAccess from "../settings/SettingsRemoteAccess.svelte";
  import SettingsSecurity from "../settings/SettingsSecurity.svelte";
  import SettingsTime from "../settings/SettingsTime.svelte";
  import UnsavedBar from "../settings/UnsavedBar.svelte";
  import Icon from "../ui/Icon.svelte";
  import PageBody from "../ui/PageBody.svelte";
  import PanelGrid, { type PanelGridCellType } from "../ui/PanelGrid.svelte";
  import RichText from "../ui/RichText.svelte";
  import SettingsLayout, { type SummaryEntryType } from "../settings/SettingsLayout.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { SITE } from "../../lib/partners.constants";
  import { AppSettingsSection } from "../../lib/state/routes.constants";
  import { sectionSpy } from "../../lib/state/section-spy.svelte";
  import { sentenceList } from "../../lib/format.utils";
  import { themeSettingLabel } from "../../platform/theme";

  type SettingsPropsType = { snapshot: SnapshotType };

  let { snapshot }: SettingsPropsType = $props();

  const current = (): GlobalSettingsType => $state.snapshot(snapshot.settings);

  let base = $state<GlobalSettingsType>(untrack(current));
  let draft = $state<GlobalSettingsType>(untrack(current));

  const edited = $derived(!sameValue(draft, base));
  // ! A field holding text it cannot save yet: the page keeps its edit until Save or Cancel.
  let invalid = $state(false);

  // ! A setting changed elsewhere meanwhile (the zoom keys, the theme button) shows here too,
  // unless the page holds an edit of that very setting.
  $effect(() => {
    const next = current();

    untrack(() => {
      if (!edited && !invalid) {
        base = next;
        draft = structuredClone(next);

        return;
      }

      for (const key of Object.keys(next) as (keyof GlobalSettingsType)[]) {
        if (sameValue(draft[key], base[key]) && !sameValue(base[key], next[key])) {
          base = { ...base, [key]: next[key] };
          draft = { ...draft, [key]: structuredClone(next[key]) };
        }
      }
    });
  });

  let autostart = $state<boolean | null>(null);
  let autostartDraft = $state(false);

  $effect(() => {
    if (!isTauri()) {
      return;
    }

    fetchAutostart()
      .then((enabled) => {
        autostart = enabled;
        autostartDraft = enabled;
      })
      .catch((e: unknown) => logWarning("autostart state unavailable", e));
  });

  const autostartEdited = $derived(autostart !== null && autostartDraft !== autostart);

  // ! The miner's name lives apart from the settings (a rename on the site comes back to it), but
  // the page saves it with its bar as any other field.
  let nameDraft = $state<string | null>(null);
  const nameEdited = $derived(
    nameDraft !== null && nameDraft.trim() !== (snapshot.site_account.miner_name.name ?? ""),
  );

  const dirty = $derived(edited || autostartEdited || nameEdited || invalid);

  let saving = $state(false);

  const save = async (): Promise<void> => {
    const globalEdited = edited;
    const toastless = globalEdited || autostartEdited;

    saving = true;

    if (nameEdited && nameDraft !== null) {
      if (
        await run(
          { command: CommandName.SET_MINER_NAME, name: nameDraft.trim() || null },
          toastless ? undefined : t.common_saved(),
        )
      ) {
        nameDraft = null;
      }
    }

    if (globalEdited) {
      const before = new Map(Object.entries(base));
      const changes = Object.fromEntries(
        Object.entries($state.snapshot(draft)).filter(
          ([key, value]) => !sameValue(value, before.get(key)),
        ),
      );
      const proxy = draft.default_proxy.trim();
      const accountProxy = draft.account_proxy.trim();
      const resolvedZone = draft.time_zone === AUTO_TIME_ZONE ? deviceTimeZone() : draft.time_zone;
      const quietWindow = { ...draft.quiet_window, time_zone: resolvedZone };

      if (
        await saveGlobalSettings({
          ...current(),
          ...changes,
          default_proxy: proxy,
          account_proxy: accountProxy,
          quiet_window: quietWindow,
        })
      ) {
        draft.default_proxy = proxy;
        draft.account_proxy = accountProxy;
        draft.quiet_window.time_zone = resolvedZone;
        base = $state.snapshot(draft);
      }
    }

    if (autostartEdited) {
      try {
        await setAutostart(autostartDraft);
        autostart = autostartDraft;

        if (!globalEdited) {
          toast(ToastKind.SUCCESS, t.common_saved());
        }
      } catch (e: unknown) {
        toast(ToastKind.ERROR, t.action_failed(), { description: describeError(e) });
      }
    }

    saving = false;
  };

  const reset = (): void => {
    base = current();
    draft = current();
    autostartDraft = autostart ?? false;
    nameDraft = null;
  };

  type SectionType = SummaryEntryType<AppSettingsSection> & {
    hint: () => string;
    cells: PanelGridCellType[];
  };

  // ! A section's hint names what it holds with the very labels the page shows, and only what this
  // install shows (Remote access and Desktop exist in the desktop app alone).
  const labelsHint = (labels: string[]): string =>
    t.settings_section_hint_list({ items: sentenceList(labels) });

  const securityCells = [
    { key: "security", wide: false, panel: security, title: () => t.security_title() },
    ...(isTauri()
      ? [
          {
            key: "remoteAccess",
            wide: false,
            panel: remoteAccess,
            title: () => t.settings_remote_access(),
          },
        ]
      : []),
    { key: "proxy", wide: false, panel: proxy, title: () => t.settings_proxy() },
    { key: "localApi", wide: true, panel: localApi, title: () => t.settings_local_api() },
  ];

  // ! One section per subject, the most used first; its anchor is the address's hash. The last
  // one holds the version and its updates; a problem or an idea goes through the bar above them.
  const sections: SectionType[] = [
    {
      key: AppSettingsSection.GENERAL,
      label: () => t.settings_section_general(),
      icon: IconName.SETTINGS,
      hint: () =>
        labelsHint([
          t.settings_language(),
          ...[themeSettingLabel()].filter((label) => label !== null),
          t.settings_time(),
          t.quiet_window_title(),
          ...(isTauri() ? [t.settings_desktop()] : []),
        ]),
      cells: [
        { key: "general", wide: false, panel: general },
        { key: "time", wide: false, panel: time },
        ...(isTauri() ? [{ key: "desktop", wide: false, panel: desktop }] : []),
      ],
    },
    {
      key: AppSettingsSection.NOTIFICATIONS,
      label: () => t.settings_section_notifications(),
      icon: IconName.BELL,
      hint: () => t.settings_section_notifications_hint(),
      cells: [{ key: "notifications", wide: true, panel: notifications }],
    },
    {
      key: AppSettingsSection.SITE,
      label: () => SITE.product,
      hint: () => labelsHint([t.settings_account_title(), t.settings_catalog()]),
      cells: [
        { key: "account", wide: false, panel: siteAccount },
        { key: "catalogue", wide: false, panel: catalogue },
      ],
    },
    {
      key: AppSettingsSection.SECURITY,
      label: () => t.settings_section_security(),
      icon: IconName.LOCK,
      hint: () => labelsHint(securityCells.map((cell) => cell.title())),
      cells: securityCells,
    },
    {
      key: AppSettingsSection.FEEDBACK,
      label: () => t.settings_section_update(),
      icon: IconName.REFRESH,
      hint: () => t.settings_section_update_hint(),
      cells: [{ key: "about", wide: false, panel: about }],
    },
  ];

  let shown = $state<string>(AppSettingsSection.GENERAL);
</script>

{#snippet general()}<SettingsGeneral bind:draft />{/snippet}

{#snippet time()}<SettingsTime bind:draft />{/snippet}

{#snippet security()}<SettingsSecurity {snapshot} bind:draft />{/snippet}

{#snippet desktop()}<SettingsDesktop bind:draft bind:autostart={autostartDraft} />{/snippet}

{#snippet proxy()}<SettingsProxy bind:draft />{/snippet}

{#snippet catalogue()}<SettingsCatalogue />{/snippet}

{#snippet notifications()}<SettingsNotifications {snapshot} bind:draft bind:invalid />{/snippet}

{#snippet siteAccount()}<SettingsAccount {snapshot} bind:nameDraft />{/snippet}

{#snippet about()}<SettingsAbout {snapshot} bind:draft />{/snippet}

{#snippet localApi()}<SettingsLocalApi />{/snippet}

{#snippet remoteAccess()}<SettingsRemoteAccess />{/snippet}

<PageBody>
  <SettingsFeedback />
  <SettingsLayout entries={sections} {shown} readable={false}>
    <div class="flex min-w-0 flex-col gap-8" {@attach sectionSpy((key) => (shown = key))}>
      {#each sections as section (section.key)}
        <section
          id={section.key}
          class="flex scroll-mt-4 flex-col gap-3"
          data-section={section.key}
          aria-labelledby="{section.key}-title"
        >
          <header class="flex flex-col gap-0.5">
            <h2 id="{section.key}-title" class="flex items-center gap-2 text-lg font-semibold">
              {#if section.icon}<Icon name={section.icon} size={18} />{/if}<RichText
                text={section.label()}
                control={true}
                lead={section.icon}
              />
            </h2>
            <p class="text-hint text-muted-foreground"><RichText text={section.hint()} /></p>
          </header>
          <PanelGrid cells={section.cells} />
        </section>
      {/each}
    </div>
  </SettingsLayout>

  {#if dirty}
    <UnsavedBar {saving} {invalid} oncancel={reset} onsave={save} />
  {/if}
</PageBody>
