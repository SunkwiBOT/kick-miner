<script lang="ts">
  import { cn } from "$lib/utils";
  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import type { ChannelType } from "../../../lib/bindings/ChannelType";
  import { IconName } from "../../../lib/icons.constants";
  import type { PointsSupportViewType } from "../../../lib/points/viewing-order";
  import ChannelAvatar from "../../ui/ChannelAvatar.svelte";
  import Icon from "../../ui/Icon.svelte";
  import RichText from "../../ui/RichText.svelte";
  import SupportBadge from "../../ui/SupportBadge.svelte";
  import Toggle from "../../ui/Toggle.svelte";
  import { AvatarSize } from "../../ui/picture.constants";

  // ! The app's support channel at the bottom of the viewing order, apart from the tier above it:
  // a gold rule naming it, then its own gold card (its picture, « Support » badge and switch,
  // always shown) saying where it stands in the list. Grey while switched off.
  type ViewingSupportPropsType = {
    account: AccountSnapshotType;
    login: string;
    view: PointsSupportViewType;
    channelOf: (login: string) => ChannelType | undefined;
    ontoggle: (login: string, enabled: boolean) => void;
  };

  let { account, login, view, channelOf, ontoggle }: ViewingSupportPropsType = $props();

  const streamers = $derived(account.settings.channel_points.streamers);
  const on = $derived(streamers.find((s) => s.login === login)?.enabled ?? false);
  const last = $derived(streamers.at(-1)?.login === login);
  const place = $derived(streamers.findIndex((s) => s.login === login) + 1);
  const channel = $derived(channelOf(login));
</script>

<div class="mt-2.5 flex items-center gap-2.5" data-support-separator>
  <span class="support-rule h-px flex-1" aria-hidden="true"></span>
  <h3
    class="inline-flex items-center gap-1.5 text-xs font-semibold tracking-wide whitespace-nowrap text-support-foreground uppercase"
  >
    <Icon name={IconName.STAR} size={13} />{view.title()}
  </h3>
  <span class="support-rule h-px flex-1 rotate-180" aria-hidden="true"></span>
</div>
<section
  class={cn("support-card flex flex-col gap-2.5 rounded-lg border px-3 py-3.5", !on && "off")}
  aria-label={view.title()}
  data-support-card
  data-support-off={on ? undefined : ""}
>
  <div class="flex items-center gap-3">
    <span class="support-picture flex shrink-0">
      <ChannelAvatar
        url={channel?.avatar_url}
        name={channel?.display_name ?? login}
        size={AvatarSize.LG}
        live={false}
        ring={on ? "var(--support-foreground)" : "var(--border-strong)"}
      />
    </span>
    <span class="flex min-w-0 flex-1 flex-col items-start gap-1">
      <h4 class="text-sm font-semibold">{view.title()}</h4>
      <SupportBadge />
    </span>
    <span class="shrink-0" data-rule-switch="SUPPORT">
      <Toggle
        checked={on}
        disabled={false}
        label={view.switchLabel()}
        onchange={(next) => ontoggle(login, next)}
      />
    </span>
  </div>
  <p class={cn("text-hint text-muted-foreground", !on && "opacity-75")} data-rule="SUPPORT">
    {#if last}<RichText
        text={(on && view.lifted?.(account, login) && view.goalText?.()) || view.text()}
      />{:else}<span data-support-in-list>
        <RichText text={view.placeText(place)} />
      </span>{/if}
  </p>
</section>

<style>
  /* ! The theme's gold: a rule fading out from its name, the card washed with it from its corner. */
  .support-rule {
    background: linear-gradient(
      90deg,
      transparent,
      color-mix(in oklab, var(--support-foreground) 35%, transparent)
    );
  }

  .support-card {
    border-color: color-mix(in oklab, var(--support-foreground) 38%, transparent);
    background: linear-gradient(
      135deg,
      var(--support) 0%,
      color-mix(in oklab, var(--support) 45%, var(--card)) 35%,
      var(--card) 85%
    );
  }

  .support-card.off {
    border-color: var(--border);
    background: color-mix(in oklab, var(--muted) 35%, transparent);
  }

  .off .support-picture {
    filter: grayscale(0.7) brightness(0.8);
  }
</style>
