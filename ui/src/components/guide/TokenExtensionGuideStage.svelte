<script lang="ts">
  import { t } from "../../lib/i18n/i18n.svelte";
  import {
    GUIDE_COLORS,
    GUIDE_FAKE_LOGIN,
    GUIDE_FAKE_NONCE,
    GuideBrowser,
    TokenExtensionGuideStep,
    TokenExtensionGuideTarget,
  } from "../../lib/guide/token-extension-guide.constants";
  import type { GuidePointType } from "../../lib/guide/step-guide.utils";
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

  type TokenExtensionGuideStagePropsType = {
    step: TokenExtensionGuideStep;
    target: string;
    caption: string;
    clickKey: number;
    // ! The clicks of the step already made.
    done: number;
    pressed: boolean;
    browser: GuideBrowser;
    // ! The store page's address, shown in the drawn address bar on the store's steps.
    storeAddress: string;
  };

  let {
    step,
    target,
    caption,
    clickKey,
    done,
    pressed,
    browser,
    storeAddress,
  }: TokenExtensionGuideStagePropsType = $props();

  const colors = Object.entries(GUIDE_COLORS)
    .map(([name, value]) => `${name}: ${value}`)
    .join("; ");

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
  let point = $state<GuidePointType>({ x: 0.5, y: 0.5 });

  // ! The pointer rests on the middle of the element it targets, a drawn one or a control of
  // the real popup, read from that element's own box once it is laid out.
  const place = (): void => {
    const element = stage?.querySelector<HTMLElement>(
      `[data-guide-target="${target}"], [data-action="${target}"]`,
    );

    if (!stage || !element) {
      return;
    }

    const frame = stage.getBoundingClientRect();
    const box = element.getBoundingClientRect();

    point = {
      x: (box.left + box.width / 2 - frame.left) / frame.width,
      y: (box.top + box.height / 2 - frame.top) / frame.height,
    };
  };

  $effect(() => {
    void [step, target, browser, done];

    const frame = window.requestAnimationFrame(place);

    return () => window.cancelAnimationFrame(frame);
  });

  $effect(() => {
    if (!stage) {
      return;
    }

    const observer = new ResizeObserver(place);

    observer.observe(stage);

    return () => observer.disconnect();
  });

  const ring = (name: TokenExtensionGuideTarget): string =>
    target === name ? "rounded-xs outline-2 outline-offset-2 outline-primary" : "";

  const firefox = $derived(browser === GuideBrowser.FIREFOX);
  const onStore = $derived(
    step === TokenExtensionGuideStep.STORE || step === TokenExtensionGuideStep.BROWSER_INSTALL,
  );
  const address = $derived(onStore ? storeAddress : "kick.com");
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

<!-- ! A placeholder line or block of an imitated page, the look of a page still loading. -->
{#snippet bone(classes: string)}
  <span class={`block rounded-xs ${classes}`}></span>
{/snippet}

{#snippet miner()}<RichText text={APP_TITLE} />{/snippet}

{#snippet storePage()}
  <div class="flex h-full flex-col bg-(--guide-store-page) text-(--guide-store-text)">
    {#if firefox}
      <div class="flex items-center gap-3 bg-(--guide-firefox-header) px-5 py-2">
        {@render bone("h-2.5 w-20 bg-white/50")}
        {@render bone("h-2 w-12 bg-white/25")}
        {@render bone("h-2 w-12 bg-white/25")}
        {@render bone("ml-auto h-4 w-28 rounded-full bg-white/15")}
      </div>
    {:else}
      <div class="flex items-center gap-3 border-b border-black/10 px-5 py-2">
        {@render bone("h-4 w-4 rounded-full bg-black/15")}
        {@render bone("h-2.5 w-24 bg-black/20")}
        {@render bone("ml-auto h-4 w-40 rounded-full bg-black/8")}
      </div>
    {/if}
    <div class="relative flex flex-col gap-3 px-6 py-4">
      <div class="flex items-center gap-3">
        <span class="grid size-10 place-items-center rounded-md bg-black/5">
          {@render extensionIcon("size-7")}
        </span>
        <div class="flex flex-col gap-1.5">
          <span class="text-base font-semibold">{t.extension_name()}</span>
          {@render bone("h-1.5 w-28 bg-black/15")}
        </div>
        <span
          class={`ml-auto rounded-full px-4 py-1.5 text-xs font-semibold text-white ${firefox ? "bg-(--guide-firefox-store)" : "bg-(--guide-chrome-store)"} ${ring(
            TokenExtensionGuideTarget.STORE_INSTALL,
          )}`}
          data-guide-target={TokenExtensionGuideTarget.STORE_INSTALL}
        >
          {firefox
            ? t.login_extension_guide_add_to_firefox()
            : t.login_extension_guide_add_to_chrome()}
        </span>
      </div>
      <div class="flex items-center gap-2">
        {@render bone("h-2 w-16 bg-amber-400/60")}
        {@render bone("h-1.5 w-10 bg-black/15")}
        {@render bone("h-1.5 w-14 bg-black/15")}
      </div>
      <p class="line-clamp-2 max-w-[70%] text-[11px] leading-snug opacity-70">
        {t.extension_store_summary()}
      </p>
      <div class="flex gap-3 border-b border-black/10 pb-1.5">
        {@render bone("h-1.5 w-12 bg-black/25")}
        {@render bone("h-1.5 w-12 bg-black/12")}
        {@render bone("h-1.5 w-12 bg-black/12")}
      </div>
      <div class="flex gap-3">
        {@render bone("aspect-video w-1/2 bg-black/8")}
        <div class="flex flex-1 flex-col gap-1.5">
          {@render bone("h-1.5 w-full bg-black/12")}
          {@render bone("h-1.5 w-11/12 bg-black/12")}
          {@render bone("h-1.5 w-4/5 bg-black/12")}
          {@render bone("h-1.5 w-2/3 bg-black/12")}
        </div>
      </div>
    </div>
  </div>
{/snippet}

{#snippet kickPage()}
  <!-- ! kick.com, signed in: its bar with an avatar, the channels on the left, a stream and its chat. -->
  <div class="flex h-full flex-col bg-(--guide-kick-page) text-white">
    <div class="flex items-center gap-3 border-b border-white/5 px-4 py-2">
      <span class="text-sm font-black tracking-tight text-(--guide-kick-green)">KICK</span>
      {@render bone("h-2 w-10 bg-white/15")}
      {@render bone("h-2 w-10 bg-white/15")}
      {@render bone("mx-auto h-4 w-40 rounded-full bg-white/8")}
      {@render bone("h-5 w-5 rounded-full bg-(--guide-kick-green)/70")}
    </div>
    <div class="flex min-h-0 flex-1 gap-3 p-3">
      <div class="flex w-24 shrink-0 flex-col gap-2.5">
        {#each [0, 1, 2, 3, 4] as index (index)}
          <div class="flex items-center gap-1.5">
            {@render bone("size-4 shrink-0 rounded-full bg-white/12")}
            {@render bone("h-1.5 flex-1 bg-white/10")}
          </div>
        {/each}
      </div>
      <div class="flex min-w-0 flex-1 flex-col gap-2">
        {@render bone("aspect-video w-full bg-white/6")}
        <div class="flex items-center gap-2">
          {@render bone("size-6 shrink-0 rounded-full bg-white/12")}
          <div class="flex flex-1 flex-col gap-1">
            {@render bone("h-2 w-1/2 bg-white/15")}
            {@render bone("h-1.5 w-1/3 bg-white/10")}
          </div>
        </div>
      </div>
      <div class="flex w-28 shrink-0 flex-col gap-2 rounded-xs bg-(--guide-kick-panel) p-2">
        {#each [0, 1, 2, 3, 4, 5] as index (index)}
          {@render bone(`h-1.5 bg-white/10 ${index % 2 === 0 ? "w-full" : "w-3/4"}`)}
        {/each}
      </div>
    </div>
  </div>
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
          {@render bone("h-1.5 w-full bg-foreground/10")}
          {@render bone("h-1.5 w-4/5 bg-foreground/10")}
          {@render bone("mt-1 h-5 w-32 bg-foreground/8")}
          {@render bone("h-5 w-28 bg-foreground/8")}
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
          <p class="text-xs font-semibold">{t.login_paste_title()}</p>
          {@render bone("h-16 w-full rounded-md border border-input bg-background")}
          {@render bone("h-1.5 w-3/4 bg-foreground/10")}
        </div>
      </div>
    {:else}
      <p class="text-sm font-semibold">{t.nav_accounts()}</p>
      <div class="flex items-center gap-3 rounded-md border border-input bg-background p-2">
        {@render bone("size-7 shrink-0 rounded-full bg-foreground/10")}
        {@render bone("h-2 w-28 bg-foreground/10")}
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
        {t.login_completed()}
      </p>
    {/if}
    <GuidePointer {point} {clickKey} {pressed} />
  </div>
{:else}
  <div
    bind:this={stage}
    role="img"
    aria-label={plainText(caption)}
    style={colors}
    class="relative aspect-video w-full overflow-hidden rounded-lg border border-input bg-(--guide-page)"
  >
    <!-- ! The browser's own chrome: a tab, an address bar and the toolbar with the extension's icon. -->
    <div class="flex items-center gap-2 border-b border-white/10 bg-(--guide-chrome) px-3 py-1.5">
      <span
        class={`h-2.5 w-24 bg-white/15 ${firefox ? "rounded-xs" : "rounded-t-md rounded-b-none"}`}
      ></span>
    </div>
    <div class="flex items-center gap-2 border-b border-white/10 bg-(--guide-bar) px-3 py-1.5">
      <span
        class={`flex-1 truncate bg-white/10 px-3 py-1 text-[11px] text-white/70 ${firefox ? "rounded-xs" : "rounded-full"}`}
      >
        {address}
      </span>
      <span class="grid size-6 place-items-center rounded-full bg-white/10">
        {#if step === TokenExtensionGuideStep.SEND}
          {@render extensionIcon("size-4")}
        {:else}
          <span class="size-3 rounded-full bg-white/20"></span>
        {/if}
      </span>
    </div>

    <div class="relative h-full">
      {#if onStore}
        {@render storePage()}
        {#if step === TokenExtensionGuideStep.BROWSER_INSTALL}
          <div class="absolute inset-0 flex items-start justify-center bg-black/35 pt-6">
            <div
              class="w-72 rounded-lg border border-white/10 bg-(--guide-chrome) p-4 text-white shadow-lg"
            >
              <p class="flex items-center gap-2 text-sm font-semibold">
                {@render extensionIcon("size-4")}
                {t.extension_name()}
              </p>
              <p class="mt-2 text-xs text-white/70">
                {t.login_extension_guide_permissions_note()}
              </p>
              <div class="mt-3 flex justify-end gap-2">
                <span class="rounded-full border border-white/20 px-3 py-1 text-xs">
                  {t.login_extension_guide_cancel()}
                </span>
                <span
                  class={`rounded-full border border-primary px-3 py-1 text-xs text-primary ${ring(
                    TokenExtensionGuideTarget.BROWSER_ADD_EXTENSION,
                  )}`}
                  data-guide-target={TokenExtensionGuideTarget.BROWSER_ADD_EXTENSION}
                >
                  {t.login_extension_guide_add_extension()}
                </span>
              </div>
            </div>
          </div>
        {/if}
      {:else}
        {@render kickPage()}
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
    </div>

    <GuidePointer {point} {clickKey} {pressed} />
  </div>
{/if}
