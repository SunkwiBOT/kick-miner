<script lang="ts">
  import { accountName } from "../../lib/accounts/account-name";
  import type { Snippet } from "svelte";

  import { SetupEnd, SetupSource, SetupStep } from "../../lib/accounts/accounts.constants";
  import { newStreamer } from "../../lib/accounts/import.svelte";
  import { sameFarmRows } from "../../lib/accounts/farm.utils";
  import type { AccountSettingsType } from "../../lib/bindings/AccountSettingsType";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import type { ChannelType } from "../../lib/bindings/ChannelType";
  import type { FarmRowType } from "../../lib/bindings/FarmRowType";
  import { dropsSwitches, setupSwitches } from "../../lib/accounts/account-switches";
  import { farmSwitches, farmsCampaigns, farmsPoints } from "../../lib/accounts/farm-switches";
  import type { StreamerSettingsType } from "../../lib/bindings/StreamerSettingsType";
  import {
    ensureChannels,
    knownChannels,
    rememberChannels,
  } from "../../lib/channels/channels.svelte";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { saveAccountSettings } from "../../lib/state/account-settings.svelte";
  import { ownsChannel } from "../../lib/accounts/own-channel";
  import { PLATFORM_FARM_SWITCHES } from "../../platform/account-switches";
  import { PLATFORM_SETUP_STREAMERS_SWITCH as setupSwitch } from "../../platform/accounts";
  import { account as accountOf, app } from "../../lib/state/app.svelte";
  import { ToastKind } from "../../lib/state/state.constants";
  import { toast } from "../../lib/state/toasts";
  import { personMarker, strong, withoutLinks } from "../../lib/text.utils";
  import AvatarStack from "../ui/AvatarStack.svelte";
  import { AvatarSize } from "../ui/picture.constants";
  import FormField from "../ui/FormField.svelte";
  import RichText from "../ui/RichText.svelte";
  import Select from "../ui/Select.svelte";
  import Setting from "../ui/Setting.svelte";
  import { MenuAlign } from "../ui/menu.constants";
  import { stepTop } from "../ui/step-top.svelte";
  import SetupActions from "./SetupActions.svelte";
  import MiningOrderList from "../account/drops/MiningOrderList.svelte";
  import SetupStepper from "./SetupStepper.svelte";
  import SetupStreamersStep from "./SetupStreamersStep.svelte";
  import SetupSummary from "./SetupSummary.svelte";
  import { isLive } from "../../lib/channels/channels.svelte";
  import ChannelLink from "../ui/ChannelLink.svelte";
  import NameList from "../ui/NameList.svelte";
  import { NameListKind } from "../ui/link.constants";

  // ! One account after a device-code login or several after a token
  // import's accounts all exist by the time this mounts: every step below
  // reasons about `accounts` as a batch, a single login being the
  // batch-of-one case.
  // ! `fresh`: every account in `accounts` was just added, none re-imported over its settings.
  type SetupWizardPropsType = {
    accounts: AccountSnapshotType[];
    fresh: boolean;
    onclose: () => void;
    finishing: boolean;
    // ! Past its first step or anything chosen: closing then asks to discard.
    dirty: boolean;
    actions: Snippet | undefined;
  };

  let {
    accounts,
    fresh,
    onclose,
    finishing = $bindable(),
    dirty = $bindable(),
    actions = $bindable(),
  }: SetupWizardPropsType = $props();

  // ! The steps' buttons go up to the dialog's footer, which stays in view while the step scrolls.
  $effect.pre(() => {
    actions = footer;

    return () => {
      actions = undefined;
    };
  });

  // ! An account list can empty out from under this step (e.g. the accounts
  // it configures get removed elsewhere while it is open): nothing left to
  // configure, so the wizard closes itself instead of indexing `accounts[0]`.
  $effect(() => {
    if (accounts.length === 0) {
      onclose();
    }
  });

  const others = $derived(
    (app.snapshot?.accounts ?? []).filter((a) => !accounts.some((subject) => subject.id === a.id)),
  );

  let picked = $state<SetupStep | null>(null);
  let source = $state<SetupSource | string>(SetupSource.DEFAULTS);

  const sourceAccount = $derived(
    source === SetupSource.DEFAULTS || accounts.some((subject) => subject.id === source)
      ? null
      : accountOf(source),
  );

  const base = $derived(sourceAccount?.settings ?? accounts[0].settings);

  // ! The switches as the wizard shows them (`setupSwitches`), by their key; each one not picked yet
  // reads the base settings.
  let pickedSwitches = $state<Record<string, boolean>>({});
  let pickedOrder = $state<FarmRowType[] | null>(null);
  let pickedStreamers = $state<StreamerSettingsType[] | null>(null);
  let streamersStep = $state<ReturnType<typeof SetupStreamersStep>>();

  // ! The base settings with the switches picked here: what every step below reads.
  const switched = $derived.by((): AccountSettingsType => {
    const settings = $state.snapshot(base);

    for (const one of setupSwitches()) {
      one.set(settings, pickedSwitches[one.key] ?? one.on(base));
    }

    return settings;
  });
  const farmRows = $derived(pickedOrder ?? base.farm.rows);
  const streamers = $derived(pickedStreamers ?? base.channel_points.streamers);
  const hides = setupSwitch?.hides;
  const listed = $derived(hides ? streamers.filter((s) => !hides(s.login)) : streamers);
  let pickedSwitch = $state<boolean | null>(null);
  const switchOn = $derived(
    pickedSwitch ??
      (fresh
        ? (setupSwitch?.fresh ?? false)
        : (setupSwitch?.current(base.channel_points.streamers) ?? false)),
  );
  const importAction = $derived(streamersStep?.importAction() ?? null);

  const sameLogins = (a: StreamerSettingsType[], b: StreamerSettingsType[]): boolean =>
    a.length === b.length && a.every((item, index) => item.login === b[index].login);

  const customized = $derived(
    setupSwitches().some((one) => one.on(switched) !== one.on(base)) ||
      !sameFarmRows(farmRows, base.farm.rows) ||
      !sameLogins(streamers, base.channel_points.streamers),
  );

  const sourceOptions = $derived([
    { value: SetupSource.DEFAULTS, label: t.login_setup_defaults() },
    ...others.map((a) => ({
      value: a.id,
      label: t.login_setup_copy_from({ account: accountName(a) }),
      image: a.avatar_url,
    })),
    ...(customized ? [{ value: SetupSource.CUSTOM, label: t.login_setup_custom() }] : []),
  ]);

  const pickSource = (value: SetupSource | string): void => {
    if (value === SetupSource.CUSTOM) {
      return;
    }

    source = value;
    pickedSwitches = {};
    pickedOrder = null;
    pickedStreamers = null;
  };

  const channelFor = (login: string): ChannelType | undefined =>
    sourceAccount?.streamers.find((view) => view.login === login)?.channel ?? knownChannels[login];

  $effect(() => {
    ensureChannels(streamers.map((s) => s.login).filter((login) => !channelFor(login)));
  });

  const addStreamers = (logins: string[], channels: ChannelType[]): void => {
    rememberChannels(channels);
    pickedStreamers = [
      ...$state.snapshot(streamers),
      ...logins
        .filter((login) => !streamers.some((s) => s.login === login))
        .map((login) => newStreamer(login)),
    ];
  };

  const removeStreamer = (login: string): void => {
    pickedStreamers = $state.snapshot(streamers).filter((item) => item.login !== login);
  };

  const steps = $derived([
    ...(others.length > 0 ? [SetupStep.START] : []),
    SetupStep.FARM,
    ...(farmsCampaigns(switched) ? [SetupStep.DROPS] : []),
    ...(farmsPoints(switched) ? [SetupStep.STREAMERS] : []),
    SetupStep.SUMMARY,
  ]);

  const step = $derived(picked !== null && steps.includes(picked) ? picked : steps[0]);
  const stepIndex = $derived(steps.indexOf(step));

  $effect(() => {
    dirty = stepIndex > 0 || source !== SetupSource.DEFAULTS || customized || pickedSwitch !== null;
  });

  $effect(() => () => {
    dirty = false;
  });

  const goTo = (index: number): void => {
    picked = steps[Math.max(0, Math.min(steps.length - 1, index))];
  };

  let ending = $state<SetupEnd | null>(null);

  const finish = async (end: SetupEnd): Promise<void> => {
    const picked = {
      switched: $state.snapshot(switched),
      farmRows: $state.snapshot(farmRows),
      streamers: $state.snapshot(streamers),
      switchOn,
    };
    // ! An account's own channel, copied from another account's list, stays out of its own; one
    // it already stores is kept.
    const streamersFor = (subject: AccountSnapshotType): StreamerSettingsType[] => {
      const stored = subject.settings.channel_points.streamers;
      const kept = picked.streamers.filter(
        (streamer) =>
          !ownsChannel(subject, channelFor(streamer.login)?.id) ||
          stored.some((item) => item.login === streamer.login),
      );

      return setupSwitch?.offered(subject) ? setupSwitch.apply(kept, picked.switchOn) : kept;
    };
    // ! Each account keeps its own proxy (already its batch's, for one
    // just imported; its own, for one re-logged-in or re-imported): the
    // wizard never has a proxy step of its own, see `ImportTokensDialog`
    // for where a token import's batch proxy is chosen instead. Nor does it
    // change how long an account keeps its predictions: a shorter time would
    // erase those it recorded.
    const settingsFor = (subject: AccountSnapshotType): AccountSettingsType => {
      const subjectBase = $state.snapshot(sourceAccount?.settings ?? subject.settings);

      const settings: AccountSettingsType = {
        ...subjectBase,
        farm: { ...subjectBase.farm, rows: picked.farmRows },
        channel_points: {
          ...subjectBase.channel_points,
          prediction_retention: subject.settings.channel_points.prediction_retention,
          streamers: streamersFor(subject),
        },
        proxy: subject.settings.proxy,
        enabled: end === SetupEnd.START,
      };

      for (const one of setupSwitches()) {
        one.set(settings, one.on(picked.switched));
      }

      return settings;
    };

    ending = end;
    finishing = true;
    const saved = await Promise.all(
      accounts.map((subject) => saveAccountSettings(subject.id, settingsFor(subject), undefined)),
    );
    finishing = false;
    ending = null;

    if (saved.every(Boolean)) {
      toast(ToastKind.SUCCESS, t.common_saved());
      onclose();
    }
  };
</script>

{#snippet stepTitle(title: string, hint: string)}
  <div class="flex flex-col gap-1">
    <h3 class="text-base font-semibold">{title}</h3>
    <p class="text-hint text-muted-foreground"><RichText text={hint} /></p>
  </div>
{/snippet}

{#snippet setupChoice(key: string, title: string, hint: string)}
  <div data-setup-switch={key}>
    <Setting
      {title}
      description={hint}
      checked={setupSwitches().some((one) => one.key === key && one.on(switched))}
      disabled={false}
      onchange={(on) => (pickedSwitches = { ...pickedSwitches, [key]: on })}
    />
  </div>
{/snippet}

{#if accounts.length > 0}
  <div class="flex flex-col gap-5" {@attach stepTop(() => step)}>
    <p class="flex items-center gap-2 text-hint text-muted-foreground">
      {#if accounts.length === 1}
        <RichText
          text={t.login_setup_for({ account: personMarker(0) })}
          people={[
            { name: accountName(accounts[0]), avatar: accounts[0].avatar_url, channel: null },
          ]}
        />
      {:else}
        <AvatarStack
          people={accounts.slice(0, 5).map((subject) => ({
            key: subject.id,
            url: subject.avatar_url,
            name: accountName(subject),
          }))}
          size={AvatarSize.SM}
        />
        <RichText text={t.login_setup_for_many({ accountCount: strong(accounts.length) })} />
      {/if}
    </p>
    <SetupStepper {steps} current={stepIndex} disabled={finishing} ongo={goTo} />

    {#if step === SetupStep.START}
      {@render stepTitle(t.login_setup_step_start(), t.login_setup_start_hint())}
      <FormField
        id="login-setup-from"
        label={t.login_setup_from()}
        hint={t.login_setup_copy_hint()}
      >
        <Select
          id="login-setup-from"
          value={customized ? SetupSource.CUSTOM : sourceAccount ? source : SetupSource.DEFAULTS}
          options={sourceOptions}
          label={t.login_setup_from()}
          align={MenuAlign.LEFT}
          searchable={true}
          onchange={pickSource}
        />
      </FormField>
    {:else if step === SetupStep.FARM}
      {@render stepTitle(
        t.login_setup_farm_title(),
        t.login_setup_farm_hint({ count: accounts.length }),
      )}
      <div class="flex flex-col divide-y rounded-lg border px-3" data-setup-switches>
        {#each farmSwitches() as { key, label, hint, links } (key)}
          {@render setupChoice(key, label(), withoutLinks(hint(), links?.("") ?? []))}
        {/each}
        {#each PLATFORM_FARM_SWITCHES as { key, title, hint } (key)}
          {@render setupChoice(key, title(), hint())}
        {/each}
      </div>
    {:else if step === SetupStep.DROPS}
      {@render stepTitle(
        t.farm_order_title(),
        t.login_setup_drops_hint({ count: accounts.length }),
      )}
      <div class="flex flex-col gap-2">
        <p class="text-hint text-muted-foreground">{t.farm_order_hint()}</p>
        <MiningOrderList
          order={farmRows}
          masters={switched.farm.masters}
          onchange={(order) => (pickedOrder = order)}
          onmaster={() => goTo(steps.indexOf(SetupStep.FARM))}
        />
      </div>
      <div class="flex flex-col divide-y rounded-lg border px-3">
        {#each dropsSwitches() as { key, title, hint } (key)}
          {@render setupChoice(key, title(), hint())}
        {/each}
      </div>
    {:else if step === SetupStep.STREAMERS}
      {@render stepTitle(
        t.login_setup_streamers_title(),
        t.login_setup_streamers_hint({ count: accounts.length }),
      )}
      <SetupStreamersStep
        bind:this={streamersStep}
        account={accounts[0]}
        owners={accounts}
        streamers={listed}
        {channelFor}
        onadd={addStreamers}
        onremove={removeStreamer}
      />
      {#if setupSwitch && accounts.some(setupSwitch.offered)}
        <Setting
          title={setupSwitch.title()}
          description={setupSwitch.hint()}
          checked={switchOn}
          disabled={false}
          onchange={(value) => (pickedSwitch = value)}
        />
      {/if}
    {:else}
      {@render stepTitle(
        t.login_setup_step_summary(),
        t.login_setup_summary_hint({ count: accounts.length }),
      )}
      <!-- ! Above the channels, whose list can be long: under it, it would go unseen. -->
      <p class="text-hint text-muted-foreground">
        {t.login_setup_later_hint({ count: accounts.length })}
      </p>
      <SetupSummary source={sourceAccount} settings={switched} {farmRows} streamers={listed} />
      {#if farmsPoints(switched) && listed.length > 0}
        <NameList kind={NameListKind.WRAP} class="gap-x-4 gap-y-2 text-hint">
          {#each listed as streamer (streamer.login)}
            {@const channel = channelFor(streamer.login)}
            <li class="min-w-0">
              <ChannelLink
                login={streamer.login}
                name={channel?.display_name ?? streamer.login}
                avatar={channel?.avatar_url}
                size={AvatarSize.SM}
                live={isLive(streamer.login)}
              />
            </li>
          {/each}
        </NameList>
      {/if}
    {/if}
  </div>
{/if}

{#snippet footer()}
  {#if accounts.length > 0}
    <SetupActions
      {step}
      {stepIndex}
      total={steps.length}
      {importAction}
      {ending}
      ongo={goTo}
      onfinish={finish}
    />
  {/if}
{/snippet}
