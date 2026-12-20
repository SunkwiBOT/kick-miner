<script lang="ts">
  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import type { ChannelType } from "../../../lib/bindings/ChannelType";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { switchOption, switchRule } from "../../../lib/points/viewing-order";
  import { PLATFORM_POINTS_FALLBACK, PLATFORM_POINTS_SUPPORT } from "../../../platform/points";
  import Panel from "../../ui/Panel.svelte";
  import RichText from "../../ui/RichText.svelte";
  import Setting from "../../ui/Setting.svelte";
  import Toggle from "../../ui/Toggle.svelte";
  import ViewingRuleBody from "./ViewingRuleBody.svelte";

  // ! What a points slot watches once no channel of the list is live: above the list, so a long list
  // never pushes it out of reach.
  type ViewingFallbacksPropsType = {
    account: AccountSnapshotType;
    channelOf: (login: string) => ChannelType | undefined;
    supportLogin: string | null;
    ontoggle: (login: string, enabled: boolean) => void;
  };

  let { account, channelOf, supportLogin, ontoggle }: ViewingFallbacksPropsType = $props();

  const points = $derived(account.settings.channel_points);
  const support = $derived(points.streamers.find((s) => s.login === supportLogin));
  const supportLast = $derived(
    supportLogin !== null && points.streamers.at(-1)?.login === supportLogin,
  );
  const supportPlace = $derived(points.streamers.findIndex((s) => s.login === supportLogin) + 1);
  const fallbackOn = $derived(PLATFORM_POINTS_FALLBACK.toggle?.on(account.settings) ?? true);
</script>

<Panel title={t.farm_viewing_fallbacks()}>
  <ol class="m-0 flex list-none flex-col p-0" data-fallbacks>
    <li class="flex flex-col gap-2 border-b py-2.5 first:pt-0 last:border-b-0 last:pb-0">
      <div class="flex items-start gap-3">
        <ViewingRuleBody
          view={PLATFORM_POINTS_FALLBACK}
          text={PLATFORM_POINTS_FALLBACK.text()}
          on={fallbackOn}
          logins={[]}
          kind="FOLLOWED"
          {channelOf}
        />
        {#if PLATFORM_POINTS_FALLBACK.toggle && PLATFORM_POINTS_FALLBACK.title}
          <span class="shrink-0 pt-0.5" data-rule-switch="FOLLOWED">
            <Toggle
              checked={fallbackOn}
              disabled={false}
              label={PLATFORM_POINTS_FALLBACK.title()}
              onchange={(on) => void switchRule(account, PLATFORM_POINTS_FALLBACK, on)}
            />
          </span>
        {/if}
      </div>
      {#if fallbackOn && PLATFORM_POINTS_FALLBACK.options}
        <div class="rounded-lg border px-3 pt-3" data-fallback-options>
          <p class="text-hint text-muted-foreground">
            <RichText text={PLATFORM_POINTS_FALLBACK.options.text()} />
          </p>
          {#each PLATFORM_POINTS_FALLBACK.options.switches as option (option.key)}
            <Setting
              title={option.title()}
              description={option.text()}
              checked={option.toggle.on(account.settings)}
              disabled={false}
              onchange={(on) => void switchOption(account, option, on)}
            />
          {/each}
        </div>
      {/if}
    </li>
    {#if support && supportLogin && supportLast && PLATFORM_POINTS_SUPPORT}
      <li class="flex items-start gap-3 py-2.5 last:pb-0">
        <ViewingRuleBody
          view={null}
          text={PLATFORM_POINTS_SUPPORT.text()}
          on={support.enabled}
          logins={[]}
          kind="SUPPORT"
          {channelOf}
        />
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
    <p class="text-hint text-muted-foreground" data-support-in-list>
      <RichText text={PLATFORM_POINTS_SUPPORT.placeText(supportPlace)} />
    </p>
  {/if}
</Panel>
