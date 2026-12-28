<script lang="ts">
  import {
    ACCOUNT_TOKEN_NAME,
    ACCOUNT_TOKEN_STORES,
  } from "../../lib/browsers/account-token.constants";
  import { KICK_SITE } from "../../lib/browsers/kick-session.constants";
  import accountTokenLogo from "../../lib/browsers/logos/account-token.svg";
  import { StoreBrowser } from "../../lib/browsers/store-browser.constants";
  import { storeAddress } from "../../lib/guide/step-guide.constants";
  import { guideRing, type StepGuideFrameType } from "../../lib/guide/step-guide.utils";
  import {
    TokenExtensionGuideStep,
    TokenExtensionGuideTarget,
  } from "../../lib/guide/token-extension-guide.constants";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { PictureExemption } from "../ui/picture.constants";
  import GuidePasteStage from "./GuidePasteStage.svelte";
  import GuideStage from "./GuideStage.svelte";
  import AccountTokenPopup from "./drawing/AccountTokenPopup.svelte";
  import GuideBrowserFrame from "./drawing/GuideBrowserFrame.svelte";
  import GuideInstallPrompt from "./drawing/GuideInstallPrompt.svelte";
  import GuideKickPage from "./drawing/GuideKickPage.svelte";
  import GuideStorePage from "./drawing/GuideStorePage.svelte";

  let { step, target, caption, done, pressed, browser }: StepGuideFrameType = $props();

  const ring = (name: TokenExtensionGuideTarget): string => guideRing(target, name);

  const firefox = $derived(browser === StoreBrowser.FIREFOX);
  const onStore = $derived(
    step === TokenExtensionGuideStep.STORE || step === TokenExtensionGuideStep.BROWSER_INSTALL,
  );
  const address = $derived(onStore ? storeAddress(ACCOUNT_TOKEN_STORES, browser) : KICK_SITE);
  const popupOpen = $derived(
    step === TokenExtensionGuideStep.COPY || (step === TokenExtensionGuideStep.OPEN && done > 0),
  );
</script>

{#snippet extensionIcon(size: string)}
  <img
    data-picture-exempt={PictureExemption.LOGO}
    class={`${size} shrink-0 select-none [image-rendering:pixelated]`}
    src={accountTokenLogo}
    alt=""
    draggable="false"
  />
{/snippet}

{#snippet toolbar()}
  <span
    class={`grid size-6 place-items-center rounded-full bg-white/10 ${ring(TokenExtensionGuideTarget.TOOLBAR_ICON)}`}
    data-guide-target={TokenExtensionGuideTarget.TOOLBAR_ICON}
  >
    {#if onStore}
      <span class="size-3 rounded-full bg-white/20"></span>
    {:else}
      {@render extensionIcon("size-4")}
    {/if}
  </span>
{/snippet}

{#if step === TokenExtensionGuideStep.PASTE}
  <GuidePasteStage {step} {target} {caption} {done} {pressed} {browser} />
{:else}
  <GuideStage
    {caption}
    {target}
    layout={[step, browser, done]}
    {done}
    {pressed}
    class="bg-(--guide-page)"
  >
    <GuideBrowserFrame {firefox} {address} {toolbar}>
      {#if onStore}
        <GuideStorePage
          {firefox}
          name={ACCOUNT_TOKEN_NAME}
          summary={t.extension_store_summary()}
          target={TokenExtensionGuideTarget.STORE_INSTALL}
          ring={ring(TokenExtensionGuideTarget.STORE_INSTALL)}
          icon={extensionIcon}
        />
        {#if step === TokenExtensionGuideStep.BROWSER_INSTALL}
          <GuideInstallPrompt
            name={ACCOUNT_TOKEN_NAME}
            note={t.login_extension_guide_permissions_note()}
            target={TokenExtensionGuideTarget.BROWSER_ADD_EXTENSION}
            ring={ring(TokenExtensionGuideTarget.BROWSER_ADD_EXTENSION)}
            icon={extensionIcon}
          />
        {/if}
      {:else}
        <GuideKickPage />
        {#if popupOpen}
          <!-- ! Account Token's popup, drawn smaller to fit the drawn window. -->
          <div
            class="absolute top-1 right-3 overflow-hidden rounded-lg border border-white/10 shadow-lg [zoom:0.5]"
          >
            <AccountTokenPopup
              copied={step === TokenExtensionGuideStep.COPY && done > 0}
              copyTarget={TokenExtensionGuideTarget.COPY}
              copyRing={ring(TokenExtensionGuideTarget.COPY)}
              icon={extensionIcon}
            />
          </div>
        {/if}
      {/if}
    </GuideBrowserFrame>
  </GuideStage>
{/if}
