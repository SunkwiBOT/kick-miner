<script lang="ts">
  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import type { ChannelType } from "../../../lib/bindings/ChannelType";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { IconName } from "../../../lib/icons.constants";
  import { switchOption, switchRule } from "../../../lib/points/viewing-order";
  import { PLATFORM_POINTS_FALLBACK } from "../../../platform/points";
  import Icon from "../../ui/Icon.svelte";
  import RichText from "../../ui/RichText.svelte";
  import Setting from "../../ui/Setting.svelte";
  import SwitchedPart from "../../ui/SwitchedPart.svelte";
  import Toggle from "../../ui/Toggle.svelte";
  import ViewingRuleBody from "./ViewingRuleBody.svelte";

  // ! What a points slot watches once no channel of the list is live: the viewing order's last
  // tier, a dashed frame titled on its border, its switch then the options every such channel is
  // watched with.
  type ViewingFallbacksPropsType = {
    account: AccountSnapshotType;
    channelOf: (login: string) => ChannelType | undefined;
  };

  let { account, channelOf }: ViewingFallbacksPropsType = $props();

  const fallbackOn = $derived(PLATFORM_POINTS_FALLBACK.toggle?.on(account.settings) ?? true);
</script>

<section
  class="relative mt-2.5 flex flex-col gap-2.5 rounded-md border border-dashed border-border-strong p-3"
  aria-label={t.farm_viewing_fallbacks()}
  data-fallbacks-section
>
  <span
    class="absolute -top-2.5 left-2.5 inline-flex max-w-[calc(100%-1.25rem)] items-center gap-1.5 bg-card px-1.5 text-xs/4.5 font-semibold text-muted-foreground"
    aria-hidden="true"
  >
    <Icon name={IconName.RADIO} size={13} />
    <span class="truncate">{t.farm_viewing_fallbacks()}</span>
  </span>
  <div class="flex flex-col gap-2.5" data-fallbacks>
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
    {#if PLATFORM_POINTS_FALLBACK.options}
      <div class="rounded-lg border bg-muted/35 px-3 pt-3" data-fallback-options>
        <SwitchedPart on={fallbackOn}>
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
        </SwitchedPart>
      </div>
    {/if}
  </div>
</section>
