<script lang="ts">
  import { cn } from "$lib/utils";
  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import type { ChannelType } from "../../../lib/bindings/ChannelType";
  import { MilestoneAction } from "../../../lib/bindings/MilestoneAction";
  import { PointsRule } from "../../../lib/bindings/PointsRule";
  import { isLive } from "../../../lib/channels/channels.svelte";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { IconName } from "../../../lib/icons.constants";
  import { reachedAction } from "../../../lib/points/milestones.utils";
  import {
    moveRule,
    ruleName,
    switchRule,
    type PointsRuleViewType,
  } from "../../../lib/points/viewing-order";
  import {
    PLATFORM_POINTS_FALLBACK,
    PLATFORM_POINTS_RULES,
    PLATFORM_POINTS_SUPPORT,
  } from "../../../platform/points";
  import ChannelLink from "../../ui/ChannelLink.svelte";
  import Icon from "../../ui/Icon.svelte";
  import OverflowNames from "../../ui/OverflowNames.svelte";
  import Panel from "../../ui/Panel.svelte";
  import PointsReasonBadge from "../../ui/PointsReasonBadge.svelte";
  import RichText from "../../ui/RichText.svelte";
  import SortableList from "../../ui/SortableList.svelte";
  import SupportBadge from "../../ui/SupportBadge.svelte";
  import Toggle from "../../ui/Toggle.svelte";
  import { AvatarSize } from "../../ui/picture.constants";

  type ViewingOrderPropsType = {
    account: AccountSnapshotType;
    channelOf: (login: string) => ChannelType | undefined;
    supportLogin: string | null;
    ontoggle: (login: string, enabled: boolean) => void;
  };

  let { account, channelOf, supportLogin, ontoggle }: ViewingOrderPropsType = $props();

  // ! A long list of live channels shows its first ones, then « +X » opening a searchable list.
  const SHOWN_CHANNELS = 5;

  const points = $derived(account.settings.channel_points);
  const support = $derived(points.streamers.find((s) => s.login === supportLogin));
  const supportLast = $derived(
    supportLogin !== null && points.streamers.at(-1)?.login === supportLogin,
  );
  const supportPlace = $derived(points.streamers.findIndex((s) => s.login === supportLogin) + 1);

  // ! What each channel's reached goals do to it, as the core ranks it.
  const reached = $derived(
    new Map(
      points.streamers.map((s) => [
        s.login,
        reachedAction(
          s,
          account.streamers.find((view) => view.login === s.login),
        ),
      ]),
    ),
  );

  // ! The live channels of the list the order ranks: DropsAlerts last of the list waits outside it,
  // and a reached goal stops its channel or keeps it for when nothing else is live.
  const live = $derived(
    points.streamers
      .filter(
        (s) =>
          s.enabled &&
          isLive(s.login) &&
          !(supportLast && s.login === supportLogin) &&
          !account.streamers.find((view) => view.login === s.login)?.paused &&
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

{#snippet liveLine(logins: string[])}
  {#if logins.length > 0}
    <span class="flex flex-wrap items-center gap-1.5 text-xs text-muted-foreground">
      {t.farm_viewing_live()}
      <OverflowNames
        items={logins}
        shown={SHOWN_CHANNELS}
        title={t.farm_viewing_live_title()}
        key={(login) => login}
        words={(login) => [login, channelOf(login)?.display_name ?? login]}
        class="gap-x-2.5 gap-y-1"
      >
        {#snippet item(login)}
          {@const channel = channelOf(login)}
          <span class="inline-flex items-center font-medium">
            <ChannelLink
              {login}
              name={channel?.display_name ?? login}
              avatar={channel?.avatar_url}
              size={AvatarSize.XS}
            />
          </span>
        {/snippet}
      </OverflowNames>
    </span>
  {/if}
{/snippet}

<!-- ! `view` null: the support channel's row, under the one « Support » badge. -->
{#snippet body(
  view: PointsRuleViewType | null,
  text: string,
  on: boolean,
  logins: string[],
  kind: string,
)}
  {@const title = view?.title?.()}
  <div class={cn("flex min-w-0 flex-1 flex-col gap-1.5", !on && "opacity-60")} data-rule={kind}>
    <span class="flex flex-wrap items-center gap-1.5">
      {#if view}
        {#each view.reasons as reason (reason)}<PointsReasonBadge {reason} />{/each}
      {:else}
        <SupportBadge />
      {/if}
    </span>
    {#if title}<span class="text-sm font-semibold">{title}</span>{/if}
    <span class={cn("leading-snug", title ? "text-hint text-muted-foreground" : "text-sm")}>
      <RichText {text} />
    </span>
    {@render liveLine(logins)}
  </div>
{/snippet}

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
    >
      {#snippet row(rule)}
        {@const view = PLATFORM_POINTS_RULES[rule]}
        {@render body(
          view,
          view.text(),
          view.toggle?.on(account.settings) ?? true,
          matches.get(rule) ?? [],
          rule,
        )}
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
  <p
    class="mt-3 mb-1 flex items-center gap-1.5 text-xs font-semibold tracking-wide text-muted-foreground uppercase"
  >
    <Icon name={IconName.RADIO} size={13} />{t.farm_viewing_fallbacks()}
  </p>
  <ol class="m-0 flex list-none flex-col p-0" data-fallbacks>
    <li class="flex items-start gap-3 border-b py-2.5 last:border-b-0">
      {@render body(
        PLATFORM_POINTS_FALLBACK,
        PLATFORM_POINTS_FALLBACK.text(),
        PLATFORM_POINTS_FALLBACK.toggle?.on(account.settings) ?? true,
        [],
        "FOLLOWED",
      )}
      {#if PLATFORM_POINTS_FALLBACK.toggle && PLATFORM_POINTS_FALLBACK.title}
        <span class="shrink-0 pt-0.5" data-rule-switch="FOLLOWED">
          <Toggle
            checked={PLATFORM_POINTS_FALLBACK.toggle.on(account.settings)}
            disabled={false}
            label={PLATFORM_POINTS_FALLBACK.title()}
            onchange={(on) => void switchRule(account, PLATFORM_POINTS_FALLBACK, on)}
          />
        </span>
      {/if}
    </li>
    {#if support && supportLogin && supportLast && PLATFORM_POINTS_SUPPORT}
      <li class="flex items-start gap-3 py-2.5">
        {@render body(null, PLATFORM_POINTS_SUPPORT.text(), support.enabled, [], "SUPPORT")}
        <span class="shrink-0 pt-0.5" data-rule-switch="SUPPORT">
          <Toggle
            checked={support.enabled}
            disabled={false}
            label={PLATFORM_POINTS_SUPPORT.switchLabel()}
            onchange={(on) => ontoggle(supportLogin, on)}
          />
        </span>
      </li>
    {/if}
  </ol>
  {#if support && !supportLast && PLATFORM_POINTS_SUPPORT}
    <p class="mt-2 text-hint text-muted-foreground" data-support-in-list>
      <RichText text={PLATFORM_POINTS_SUPPORT.placeText(supportPlace)} />
    </p>
  {/if}
</Panel>
