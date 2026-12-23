<script lang="ts">
  import { cn } from "$lib/utils";
  import type { ChannelType } from "../../../lib/bindings/ChannelType";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import type { PointsRuleViewType } from "../../../lib/points/viewing-order";
  import ChannelLink from "../../ui/ChannelLink.svelte";
  import InfoTip from "../../ui/InfoTip.svelte";
  import OverflowNames from "../../ui/OverflowNames.svelte";
  import PointsReasonBadge from "../../ui/PointsReasonBadge.svelte";
  import RichText from "../../ui/RichText.svelte";
  import { AvatarSize } from "../../ui/picture.constants";

  // ! One rule of the viewing order or of what is watched when no listed channel is live: its
  // badges, its title, its text and the live channels it takes.
  type ViewingRuleBodyPropsType = {
    view: Omit<PointsRuleViewType, "summary">;
    text: string;
    on: boolean;
    logins: string[];
    kind: string;
    channelOf: (login: string) => ChannelType | undefined;
  };

  let { view, text, on, logins, kind, channelOf }: ViewingRuleBodyPropsType = $props();

  // ! A long list of live channels shows its first ones, then « +X » opening a searchable list.
  const SHOWN_CHANNELS = 5;

  const title = $derived(view.title?.());
</script>

<div class={cn("flex min-w-0 flex-1 flex-col gap-1.5", !on && "opacity-60")} data-rule={kind}>
  <span class="flex flex-wrap items-center gap-1.5">
    {#each view.reasons as reason (reason)}<PointsReasonBadge {reason} />{/each}
  </span>
  {#if title}<span class="flex items-center gap-1.5 text-sm font-semibold">
      {title}{#if view.info}<InfoTip {title} text={view.info()} />{/if}
    </span>{/if}
  <span class={cn("leading-snug", title ? "text-hint text-muted-foreground" : "text-sm")}>
    <RichText {text} />
  </span>
  {#if view.note}
    <span
      class="border-l-2 border-border-strong pl-2 text-xs leading-snug text-muted-foreground"
      data-rule-note
    >
      <RichText text={view.note()} />
    </span>
  {/if}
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
</div>
