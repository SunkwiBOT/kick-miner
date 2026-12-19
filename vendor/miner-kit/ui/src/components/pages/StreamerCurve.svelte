<script lang="ts">
  import { untrack } from "svelte";
  import { Skeleton } from "$lib/components/ui/skeleton";
  import { fetchHistoryCurve } from "../../lib/api/client";
  import type { HistoryCurveResponseType } from "../../lib/bindings/HistoryCurveResponseType";
  import type { SnapshotType } from "../../lib/bindings/SnapshotType";
  import {
    accountChannel,
    ensureChannels,
    knownChannels,
  } from "../../lib/channels/channels.svelte";
  import { describeError } from "../../lib/errors/errors.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { app } from "../../lib/state/app.svelte";
  import { queryParams, replaceQuery } from "../../lib/state/address.svelte";
  import { accountIdOfLogin } from "../../lib/accounts/account-filter.utils";
  import { RouteParam } from "../../lib/state/routes.constants";
  import { tabOfSlug } from "../../lib/state/tabs.utils";
  import { MenuAlign } from "../ui/menu.constants";
  import BalanceCurveChart from "../stats/charts/BalanceCurveChart.svelte";
  import CurveLegend from "../stats/charts/CurveLegend.svelte";
  import {
    CURVE_EXPANDED_CLASSES,
    CURVE_EXPANDED_HEIGHT,
    CURVE_HEIGHT,
    STATS_PERIOD_PARAM,
    STATS_PERIODS,
  } from "../stats/stats.constants";
  import type { StatsCurveViewType, StatsPeriodDaysType } from "../stats/stats.types";
  import { clampPeriod, periodRange } from "../stats/stats.utils";
  import StatsPeriodSelector from "../stats/StatsPeriodSelector.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import RetryButton from "../ui/RetryButton.svelte";
  import EmptyState from "../ui/EmptyState.svelte";
  import IconButton from "../ui/IconButton.svelte";
  import PageBody from "../ui/PageBody.svelte";
  import PageHeader from "../ui/PageHeader.svelte";
  import Panel from "../ui/Panel.svelte";
  import Select from "../ui/Select.svelte";
  import Filter from "../ui/Filter.svelte";
  import FilterBar from "../ui/FilterBar.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import ChannelLink from "../ui/ChannelLink.svelte";
  import { IconName } from "../../lib/icons.constants";

  type StreamerCurvePropsType = { snapshot: SnapshotType };

  let { snapshot }: StreamerCurvePropsType = $props();

  const isStatsPeriod = (value: number): value is StatsPeriodDaysType =>
    STATS_PERIODS.some((period) => period === value);

  const urlParams = untrack(queryParams);
  const urlAccount = accountIdOfLogin(
    untrack(() => snapshot.accounts),
    urlParams.get(RouteParam.ACCOUNT),
  );
  const urlChannel = urlParams.get(RouteParam.CHANNEL);
  const urlPeriod = tabOfSlug(
    STATS_PERIOD_PARAM,
    STATS_PERIODS,
    urlParams.get(STATS_PERIOD_PARAM.param),
  );

  const target =
    untrack(() => app.statsCurveTarget) ??
    (urlAccount && urlChannel ? { accountId: urlAccount, channel: urlChannel } : null);

  app.statsCurveTarget = null;

  let accountId = $state<string | null>(
    target?.accountId ?? untrack(() => snapshot.accounts[0]?.id ?? null),
  );
  let selectedChannel = $state<string | null>(target?.channel ?? null);
  // ! Opened from the stats page's top streamers list: starts on the period
  // that list was already showing, not always 7 days.
  let selectedPeriod = $state<StatsPeriodDaysType>(
    target && "period" in target && isStatsPeriod(target.period)
      ? target.period
      : urlPeriod !== undefined
        ? urlPeriod
        : 7,
  );

  const account = $derived(snapshot.accounts.find((a) => a.id === accountId) ?? null);
  const retentionDays = $derived(snapshot.history_retention_days ?? null);
  const period = $derived(clampPeriod(selectedPeriod, retentionDays));

  const accountOptions = $derived(
    snapshot.accounts.map((a) => ({ value: a.id, label: a.display_name, image: a.avatar_url })),
  );

  // ! Keeps the requested streamer as an option even when it is no longer in
  // the account's live `streamers` list, so a reload or a direct link never
  // silently swaps it for another streamer; falls back to a channel known
  // only by login through `knownChannels`/`ensureChannels` below.
  const streamerOptions = $derived.by(() => {
    const resolved = (account?.streamers ?? [])
      .filter((streamer) => streamer.channel)
      .map((streamer) => ({
        value: streamer.login,
        label: streamer.channel?.display_name ?? streamer.login,
        image: streamer.channel?.avatar_url,
      }));

    if (selectedChannel && !resolved.some((option) => option.value === selectedChannel)) {
      const known = account
        ? accountChannel(account, selectedChannel)
        : knownChannels[selectedChannel];

      resolved.push({
        value: selectedChannel,
        label: known?.display_name ?? selectedChannel,
        image: known?.avatar_url,
      });
    }

    return resolved.sort((a, b) => a.label.localeCompare(b.label));
  });

  // ! `selectedChannel` is the user's own choice (kept as an option above
  // even when no longer live); falls back to the first known streamer only
  // while nothing has been chosen yet, with no effect writing state.
  const channel = $derived(selectedChannel ?? streamerOptions[0]?.value ?? null);

  $effect(() => {
    if (channel) {
      ensureChannels([channel]);
    }
  });

  const currentStreamer = $derived(streamerOptions.find((option) => option.value === channel));

  const now = Date.now();

  const { since, until } = $derived(periodRange(period, now));

  // ! Bumped by every new query so a slower, now-stale answer to an earlier
  // account/channel/period combination is dropped instead of landing after
  // a newer one.
  let curveGeneration = 0;

  // ! Every points event of the period, read whole by the chart: never proxied one by one.
  let curve = $state.raw<HistoryCurveResponseType | null>(null);
  let loading = $state(true);
  let problem = $state<string | null>(null);
  let attempt = $state(0);
  // ! A zoom into the period, shared by the page's chart and the expanded one; a new query starts unzoomed.
  let view = $state<StatsCurveViewType | null>(null);

  // ! The server clamps `since`/`until` to the account's retention: the
  // curve's X domain follows that clamped span, not the client's request.
  const domainStart = $derived(Date.parse(curve?.since ?? since));
  const domainEnd = $derived(Date.parse(curve?.until ?? until));

  $effect(() => {
    void attempt;
    const currentAccountId = accountId;
    const currentChannel = channel;
    const sinceValue = since;
    const untilValue = until;
    const requestGeneration = ++curveGeneration;

    if (!currentAccountId || !currentChannel) {
      curve = null;
      loading = false;

      return;
    }

    loading = true;
    problem = null;
    view = null;

    fetchHistoryCurve({
      account_id: currentAccountId,
      channel: currentChannel,
      since: sinceValue,
      until: untilValue,
    })
      .then((result) => {
        if (requestGeneration === curveGeneration) {
          curve = result;
        }
      })
      .catch((e: unknown) => {
        if (requestGeneration === curveGeneration) {
          problem = describeError(e);
        }
      })
      .finally(() => {
        if (requestGeneration === curveGeneration) {
          loading = false;
        }
      });
  });

  // ! Keeps a reload or a copied link on the same account/streamer/period.
  $effect(() => {
    const shown = { account: account?.login, channel, slug: STATS_PERIOD_PARAM.slugs[period] };

    untrack(() =>
      replaceQuery((query) => {
        for (const [param, value] of [
          [RouteParam.ACCOUNT, shown.account],
          [RouteParam.CHANNEL, shown.channel],
        ] as const) {
          if (value) {
            query.set(param, value);
          } else {
            query.delete(param);
          }
        }

        query.set(STATS_PERIOD_PARAM.param, shown.slug);
      }),
    );
  });

  const events = $derived(curve?.events ?? []);
  const empty = $derived(events.length === 0);

  let expanded = $state(false);

  const ariaLabel = $derived(t.stats_curve_aria({ streamer: currentStreamer?.label ?? "" }));
</script>

{#snippet zoomActions()}
  {#if view}
    <TextButton
      label={t.stats_curve_zoom_reset()}
      icon={IconName.ZOOM_OUT}
      variant={ButtonVariant.GHOST}
      size={ButtonSize.SM}
      type={ButtonType.BUTTON}
      disabled={false}
      onclick={() => (view = null)}
    />
  {/if}
{/snippet}

{#snippet zoomHint()}
  <p class="text-hint text-muted-foreground">{t.stats_curve_zoom_hint()}</p>
{/snippet}

<PageBody>
  <PageHeader>
    <FilterBar>
      {#snippet filters()}
        <Filter>
          <Select
            value={accountId}
            options={accountOptions}
            label={t.common_account()}
            align={MenuAlign.LEFT}
            searchable={true}
            onchange={(next) => (accountId = next)}
          />
        </Filter>
        <Filter>
          <Select
            value={channel}
            options={streamerOptions}
            label={t.stats_curve_streamer_label()}
            placeholder={t.stats_curve_streamer_empty()}
            align={MenuAlign.LEFT}
            channelShape={true}
            searchable={true}
            onchange={(next) => (selectedChannel = next)}
          />
        </Filter>
      {/snippet}
      {#snippet actions()}
        <StatsPeriodSelector
          value={period}
          retention={snapshot.settings.history_retention}
          {retentionDays}
          onchange={(next) => (selectedPeriod = next)}
        />
      {/snippet}
    </FilterBar>
  </PageHeader>

  {#if !account || streamerOptions.length === 0}
    <EmptyState text={t.stats_curve_no_streamer()} icon={IconName.CHART} />
  {:else if loading && curve === null && !problem}
    <Panel title={t.stats_curve_title()}><Skeleton class="h-56 w-full" /></Panel>
  {:else if problem}
    <EmptyState title={t.stats_load_failed()} text={problem} icon={IconName.ALERT}>
      {#snippet action()}<RetryButton onclick={() => (attempt += 1)} />{/snippet}
    </EmptyState>
  {:else if empty}
    <EmptyState text={t.stats_curve_empty()} icon={IconName.CHANNEL_POINTS} />
  {:else}
    <Panel title={t.stats_curve_title()}>
      {#snippet actions()}
        {@render zoomActions()}
        <IconButton
          icon={IconName.MAXIMIZE}
          label={t.stats_curve_expand()}
          tooltip={t.stats_curve_expand()}
          busy={false}
          disabled={false}
          variant={ButtonVariant.GHOST}
          size={ButtonSize.SM}
          onclick={() => (expanded = true)}
        />
      {/snippet}
      <BalanceCurveChart
        {events}
        {domainStart}
        {domainEnd}
        height={CURVE_HEIGHT}
        {ariaLabel}
        {view}
        onview={(next) => (view = next)}
      />
      <CurveLegend />
      {@render zoomHint()}
    </Panel>
    <Dialog
      open={expanded}
      title={t.stats_curve_title()}
      wide={true}
      class={CURVE_EXPANDED_CLASSES}
      dismissible={true}
      dirty={false}
      busy={false}
      closeLabel={t.common_close()}
      onclose={() => (expanded = false)}
    >
      {#if channel && currentStreamer}
        <div class="flex items-center justify-between gap-2">
          <ChannelLink
            login={channel}
            name={currentStreamer.label}
            avatar={currentStreamer.image}
          />
          {@render zoomActions()}
        </div>
      {:else if view}
        <div class="flex justify-end">{@render zoomActions()}</div>
      {/if}
      <BalanceCurveChart
        {events}
        {domainStart}
        {domainEnd}
        height={CURVE_EXPANDED_HEIGHT}
        {ariaLabel}
        {view}
        onview={(next) => (view = next)}
      />
      <CurveLegend />
      {@render zoomHint()}
    </Dialog>
  {/if}
</PageBody>
