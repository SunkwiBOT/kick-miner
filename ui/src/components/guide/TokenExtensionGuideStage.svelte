<script lang="ts">
  import { MINER_CONNECT_STORES } from "../../lib/browsers/miner-connect.constants";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { StoreBrowser } from "../../lib/browsers/store-browser.constants";
  import { GUIDE_COLORS_STYLE, storeAddress } from "../../lib/guide/step-guide.constants";
  import {
    GUIDE_FAKE_LOGIN,
    GUIDE_FAKE_NONCE,
    TokenExtensionGuideStep,
    TokenExtensionGuideTarget,
  } from "../../lib/guide/token-extension-guide.constants";
  import { guideRing, type StepGuideFrameType } from "../../lib/guide/step-guide.utils";
  import { IconName } from "../../lib/icons.constants";
  import { plainText } from "../../lib/text.utils";
  import { APP_TITLE } from "../../platform/platform.constants";
  import { PictureExemption } from "../ui/picture.constants";
  import iconUrl from "../../../../miner-connect/icon.svg";
  import { PROTOCOL_VERSION } from "../../../../miner-connect/protocol/handoff";
  import { SendResult } from "../../../../miner-connect/protocol/miner-client";
  import { KICK_PROVIDER } from "../../../../miner-connect/protocol/providers/kick";
  import {
    textVariables,
    type ExtensionText,
    type TextVariablesType,
  } from "../../../../miner-connect/texts";
  import MinerConnectPopup from "./popup/MinerConnectPopup.svelte";
  import Icon from "../ui/Icon.svelte";
  import RichText from "../ui/RichText.svelte";
  import GuidePointer from "./GuidePointer.svelte";
  import GuideBone from "./drawing/GuideBone.svelte";
  import GuideBrowserFrame from "./drawing/GuideBrowserFrame.svelte";
  import GuideInstallPrompt from "./drawing/GuideInstallPrompt.svelte";
  import GuideKickPage from "./drawing/GuideKickPage.svelte";
  import GuideStorePage from "./drawing/GuideStorePage.svelte";

  let { step, target, caption, done, pressed, browser }: StepGuideFrameType = $props();

  // ! Miner Connect's popup in this app's language: its texts are this app's messages.
  const text = (key: ExtensionText, variables?: TextVariablesType): string =>
    t[key](variables ?? textVariables(KICK_PROVIDER));
  // ! The session the popup shows: the desktop app's address.
  const handoff = {
    origin: KICK_PROVIDER.desktopMinerUrl,
    nonce: GUIDE_FAKE_NONCE,
    expiresAt: 0,
    v: PROTOCOL_VERSION,
  };

  let stage = $state<HTMLElement | null>(null);
  // ! A drawn element by its `data-guide-target`, or a control of the real popup by its
  // `data-action`.
  const selector = $derived(`[data-guide-target="${target}"], [data-action="${target}"]`);

  const ring = (name: TokenExtensionGuideTarget): string => guideRing(target, name);

  const firefox = $derived(browser === StoreBrowser.FIREFOX);
  const onStore = $derived(
    step === TokenExtensionGuideStep.STORE || step === TokenExtensionGuideStep.BROWSER_INSTALL,
  );
  const address = $derived(
    onStore ? storeAddress(MINER_CONNECT_STORES, browser) : KICK_PROVIDER.site,
  );
  const sent = $derived(step === TokenExtensionGuideStep.SEND && done > 0);
</script>

{#snippet extensionIcon(size: string)}
  <img
    data-picture-exempt={PictureExemption.LOGO}
    class={`${size} shrink-0 select-none [image-rendering:pixelated]`}
    src={iconUrl}
    alt=""
    draggable="false"
  />
{/snippet}

{#snippet miner()}<RichText text={APP_TITLE} />{/snippet}

{#snippet toolbar()}
  <span class="grid size-6 place-items-center rounded-full bg-white/10">
    {#if step === TokenExtensionGuideStep.SEND}
      {@render extensionIcon("size-4")}
    {:else}
      <span class="size-3 rounded-full bg-white/20"></span>
    {/if}
  </span>
{/snippet}

<!-- ! A picture for a screen reader, named by the step's caption. -->
{#if step === TokenExtensionGuideStep.CONNECT || step === TokenExtensionGuideStep.ADDED}
  <!-- ! Kick Miner itself: « Add an account » with its button, then the account it receives. -->
  <div
    bind:this={stage}
    role="img"
    aria-label={plainText(caption)}
    class="relative flex aspect-video w-full flex-col gap-3 overflow-hidden rounded-lg border border-input bg-card p-4"
  >
    {#if step === TokenExtensionGuideStep.CONNECT}
      <p class="text-sm font-semibold">{t.accounts_add()}</p>
      <div class="grid flex-1 grid-cols-2 gap-4">
        <div class="flex flex-col gap-2">
          <p class="text-xs font-semibold">{t.login_connect_title()}</p>
          <GuideBone class="h-1.5 w-full bg-foreground/10" />
          <GuideBone class="h-1.5 w-4/5 bg-foreground/10" />
          <GuideBone class="mt-1 h-5 w-32 bg-foreground/8" />
          <GuideBone class="h-5 w-28 bg-foreground/8" />
          <span
            class={`mt-1 w-fit rounded-md bg-primary px-3 py-1.5 text-xs font-semibold text-primary-foreground ${ring(
              TokenExtensionGuideTarget.CONNECT_BUTTON,
            )}`}
            data-guide-target={TokenExtensionGuideTarget.CONNECT_BUTTON}
          >
            {t.login_connect_button()}
          </span>
        </div>
        <div class="flex flex-col gap-2">
          <p class="text-xs font-semibold">{t.login_cookie_editor_title()}</p>
          <GuideBone class="h-16 w-full rounded-md border border-input bg-background" />
          <GuideBone class="h-1.5 w-3/4 bg-foreground/10" />
        </div>
      </div>
    {:else}
      <p class="text-sm font-semibold">{t.nav_accounts()}</p>
      <div class="flex items-center gap-3 rounded-md border border-input bg-background p-2">
        <GuideBone class="size-7 shrink-0 rounded-full bg-foreground/10" />
        <GuideBone class="h-2 w-28 bg-foreground/10" />
      </div>
      <div
        class={`flex items-center gap-3 rounded-md border border-input bg-background p-2 ${ring(
          TokenExtensionGuideTarget.NEW_ACCOUNT,
        )}`}
        data-guide-target={TokenExtensionGuideTarget.NEW_ACCOUNT}
      >
        <span
          class="grid size-7 place-items-center rounded-full bg-primary/20 text-sm font-semibold text-primary"
        >
          {GUIDE_FAKE_LOGIN.charAt(0).toUpperCase()}
        </span>
        <span class="flex-1 text-sm font-medium">{GUIDE_FAKE_LOGIN}</span>
      </div>
      <p class="flex items-center gap-2 text-sm text-success-foreground">
        <Icon name={IconName.CHECK} size={16} />
        {t.login_succeeded()}
      </p>
    {/if}
    <GuidePointer {stage} {selector} layout={[step, browser, done]} clickKey={done} {pressed} />
  </div>
{:else}
  <div
    bind:this={stage}
    role="img"
    aria-label={plainText(caption)}
    style={GUIDE_COLORS_STYLE}
    class="relative aspect-video w-full overflow-hidden rounded-lg border border-input bg-(--guide-page)"
  >
    <GuideBrowserFrame {firefox} {address} {toolbar}>
      {#if onStore}
        <GuideStorePage
          {firefox}
          name={t.extension_name()}
          summary={t.extension_store_summary()}
          target={TokenExtensionGuideTarget.STORE_INSTALL}
          ring={ring(TokenExtensionGuideTarget.STORE_INSTALL)}
          icon={extensionIcon}
        />
        {#if step === TokenExtensionGuideStep.BROWSER_INSTALL}
          <GuideInstallPrompt
            name={t.extension_name()}
            note={t.login_extension_guide_permissions_note()}
            target={TokenExtensionGuideTarget.BROWSER_ADD_EXTENSION}
            ring={ring(TokenExtensionGuideTarget.BROWSER_ADD_EXTENSION)}
            icon={extensionIcon}
          />
        {/if}
      {:else}
        <GuideKickPage />
        <!-- ! Miner Connect's popup, drawn smaller. -->
        <div
          class="absolute top-1 right-3 origin-top-right overflow-hidden rounded-lg border border-white/10 shadow-lg [zoom:0.72]"
        >
          <MinerConnectPopup
            {text}
            provider={KICK_PROVIDER}
            {handoff}
            result={sent ? SendResult.ADDED : null}
            highlight={target}
            {miner}
          />
        </div>
      {/if}
    </GuideBrowserFrame>

    <GuidePointer {stage} {selector} layout={[step, browser, done]} clickKey={done} {pressed} />
  </div>
{/if}
