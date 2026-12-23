<script lang="ts">
  import { streamerView } from "../../../lib/accounts/streamer-view.utils";
  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import type { ChannelType } from "../../../lib/bindings/ChannelType";
  import { MilestoneAction } from "../../../lib/bindings/MilestoneAction";
  import { PointsRule } from "../../../lib/bindings/PointsRule";
  import { isLive } from "../../../lib/channels/channels.svelte";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { reachedAction } from "../../../lib/points/milestones.utils";
  import { moveRule, ruleName, switchRule } from "../../../lib/points/viewing-order";
  import { PLATFORM_POINTS_RULES, PLATFORM_POINTS_SUPPORT } from "../../../platform/points";
  import Panel from "../../ui/Panel.svelte";
  import SortableList from "../../ui/SortableList.svelte";
  import Toggle from "../../ui/Toggle.svelte";
  import { ListSize } from "../../ui/virtual-list.constants";
  import ViewingFallbacks from "./ViewingFallbacks.svelte";
  import ViewingRuleBody from "./ViewingRuleBody.svelte";
  import ViewingSupport from "./ViewingSupport.svelte";

  type ViewingOrderPropsType = {
    account: AccountSnapshotType;
    channelOf: (login: string) => ChannelType | undefined;
    supportLogin: string | null;
    ontoggle: (login: string, enabled: boolean) => void;
  };

  let { account, channelOf, supportLogin, ontoggle }: ViewingOrderPropsType = $props();

  const points = $derived(account.settings.channel_points);
  const supportLast = $derived(
    supportLogin !== null && points.streamers.at(-1)?.login === supportLogin,
  );

  const lifted = $derived(
    supportLogin !== null && PLATFORM_POINTS_SUPPORT?.lifted?.(account, supportLogin) === true,
  );

  // ! What each channel's reached goals do to it, as the core ranks it.
  const reached = $derived(
    new Map(
      points.streamers.map((s) => [s.login, reachedAction(s, streamerView(account, s.login))]),
    ),
  );

  // ! The live channels of the list the order ranks: DropsAlerts last of the list waits outside it
  // unless a goal under way lifts it,
  // and a reached goal stops its channel or keeps it for when nothing else is live.
  const live = $derived(
    points.streamers
      .filter(
        (s) =>
          s.enabled &&
          isLive(s.login) &&
          !(supportLast && !lifted && s.login === supportLogin) &&
          !streamerView(account, s.login)?.paused &&
          reached.get(s.login) !== MilestoneAction.STOP &&
          reached.get(s.login) !== MilestoneAction.ALONE,
      )
      .map((s) => s.login),
  );

  // ! Each rule takes the live channels it matches that the rules above it left; a switched-off
  // rule takes none. A channel its reached goal lowers is the « goal reached » rule's alone.
  const matches = $derived.by((): Map<PointsRule, string[]> => {
    const taken = new Set<string>();
    const out = new Map<PointsRule, string[]>();

    for (const rule of points.rule_order) {
      const view = PLATFORM_POINTS_RULES[rule];
      const on = view.toggle?.on(account.settings) ?? true;
      const lowering = rule === PointsRule.MILESTONE_REACHED;
      const found = on
        ? live.filter(
            (login) =>
              !taken.has(login) &&
              (reached.get(login) === MilestoneAction.LAST) === lowering &&
              view.takes(account, login),
          )
        : [];

      found.forEach((login) => taken.add(login));
      out.set(rule, found);
    }

    return out;
  });
</script>

<Panel title={t.channel_points_order_title()} description={t.farm_viewing_hint()}>
  <div data-viewing-order>
    <SortableList
      items={points.rule_order}
      key={(rule) => rule}
      name={(rule) => ruleName(PLATFORM_POINTS_RULES[rule])}
      empty=""
      upLabel={t.common_up()}
      downLabel={t.common_down()}
      onreorder={(order, moved) => void moveRule(account, order, moved)}
      size={ListSize.WHOLE}
    >
      {#snippet row(rule)}
        {@const view = PLATFORM_POINTS_RULES[rule]}
        <ViewingRuleBody
          {view}
          text={view.text()}
          on={view.toggle?.on(account.settings) ?? true}
          logins={matches.get(rule) ?? []}
          kind={rule}
          {channelOf}
        />
      {/snippet}
      {#snippet actions(rule)}
        {@const view = PLATFORM_POINTS_RULES[rule]}
        {#if view.toggle && view.title}
          <span data-rule-switch={rule}>
            <Toggle
              checked={view.toggle.on(account.settings)}
              disabled={false}
              label={view.title()}
              onchange={(on) => void switchRule(account, view, on)}
            />
          </span>
        {/if}
      {/snippet}
    </SortableList>
  </div>
  <ViewingFallbacks {account} {channelOf} />
  {#if PLATFORM_POINTS_SUPPORT && supportLogin && points.streamers.some((s) => s.login === supportLogin)}
    <ViewingSupport
      {account}
      login={supportLogin}
      view={PLATFORM_POINTS_SUPPORT}
      {channelOf}
      {ontoggle}
    />
  {/if}
</Panel>
