<script lang="ts">
  import { t } from "../../lib/i18n/i18n.svelte";
  import { StoreBrowser } from "../../lib/browsers/store-browser.constants";
  import {
    COOKIE_EDITOR_NAME,
    COOKIE_EDITOR_STORES,
  } from "../../lib/browsers/cookie-editor.constants";
  import cookieEditorLogo from "../../lib/browsers/logos/cookie-editor.svg";
  import {
    CookieEditorGuideStep,
    CookieEditorGuideTarget,
    GUIDE_COOKIE_NAMES,
    GUIDE_FAKE_SESSION_TOKEN,
  } from "../../lib/guide/cookie-editor-guide.constants";
  import { GUIDE_COLORS_STYLE, storeAddress } from "../../lib/guide/step-guide.constants";
  import { guideRing, type StepGuideFrameType } from "../../lib/guide/step-guide.utils";
  import { plainText } from "../../lib/text.utils";
  import { KICK_PROVIDER } from "../../../../miner-connect/protocol/providers/kick";
  import { edgeFade } from "../ui/edge-fade.utils";
  import { PictureExemption } from "../ui/picture.constants";
  import GuidePointer from "./GuidePointer.svelte";
  import GuideBrowserFrame from "./drawing/GuideBrowserFrame.svelte";
  import GuideInstallPrompt from "./drawing/GuideInstallPrompt.svelte";
  import GuideKickPage from "./drawing/GuideKickPage.svelte";
  import GuideStorePage from "./drawing/GuideStorePage.svelte";

  let { step, target, caption, done, pressed, browser }: StepGuideFrameType = $props();

  let stage = $state<HTMLElement | null>(null);
  const selector = $derived(`[data-guide-target="${target}"]`);

  const ring = (name: CookieEditorGuideTarget): string => guideRing(target, name);

  const firefox = $derived(browser === StoreBrowser.FIREFOX);
  const onStore = $derived(
    step === CookieEditorGuideStep.STORE || step === CookieEditorGuideStep.BROWSER_INSTALL,
  );
  const address = $derived(
    onStore ? storeAddress(COOKIE_EDITOR_STORES, browser) : KICK_PROVIDER.site,
  );
  const showAllowPrompt = $derived(
    step === CookieEditorGuideStep.PERMISSION && target === CookieEditorGuideTarget.BROWSER_ALLOW,
  );
  const panelOpen = $derived(
    (step === CookieEditorGuideStep.PERMISSION && !showAllowPrompt) ||
      step === CookieEditorGuideStep.COOKIE_ROW ||
      step === CookieEditorGuideStep.COPY,
  );
  // ! The value is copied by the copy step's second click, its last.
  const copied = $derived(step === CookieEditorGuideStep.COPY && done >= 2);
  const pasted = $derived(step === CookieEditorGuideStep.PASTE && done >= 1);

  // ! The session cookie's row is centred in the cookie list, scrolling that list alone: never
  // the page or the dialog around the guide.
  const reveal = (node: HTMLElement): void => {
    const list = node.parentElement;

    if (!list) {
      return;
    }

    const row = node.getBoundingClientRect();
    const frame = list.getBoundingClientRect();

    list.scrollTop += row.top - frame.top - (list.clientHeight - row.height) / 2;
  };
</script>

{#snippet cookieIcon(size: string)}
  <img
    data-picture-exempt={PictureExemption.LOGO}
    class={`${size} shrink-0 select-none`}
    src={cookieEditorLogo}
    alt=""
    draggable="false"
  />
{/snippet}

{#snippet toolbar()}
  <span
    class={`grid size-6 place-items-center rounded-full bg-white/10 ${ring(CookieEditorGuideTarget.TOOLBAR_ICON)}`}
    data-guide-target={CookieEditorGuideTarget.TOOLBAR_ICON}
  >
    {#if step >= CookieEditorGuideStep.TOOLBAR}
      {@render cookieIcon("size-4")}
    {:else}
      <span class="size-3 rounded-full bg-white/20"></span>
    {/if}
  </span>
{/snippet}

<!-- ! A picture for a screen reader, named by the step's caption. -->
{#if step === CookieEditorGuideStep.PASTE}
  <!-- ! Kick Miner's own paste box: the guide's last step hands the value back to the app. -->
  <div
    bind:this={stage}
    role="img"
    aria-label={plainText(caption)}
    class="relative flex aspect-video w-full flex-col gap-3 overflow-hidden rounded-lg border border-input bg-card p-4"
  >
    <p class="text-sm font-semibold">{t.login_cookie_editor_title()}</p>
    <div
      class={`min-h-20 flex-1 rounded-md border border-input bg-background p-2 font-mono text-xs break-all ${ring(
        CookieEditorGuideTarget.PASTE_FIELD,
      )}`}
      data-guide-target={CookieEditorGuideTarget.PASTE_FIELD}
    >
      {#if pasted}{GUIDE_FAKE_SESSION_TOKEN}{/if}
    </div>
    <div class="flex justify-end">
      <span
        class={`rounded-md bg-primary px-3 py-1.5 text-xs font-semibold text-primary-foreground ${ring(
          CookieEditorGuideTarget.IMPORT_BUTTON,
        )}`}
        data-guide-target={CookieEditorGuideTarget.IMPORT_BUTTON}
      >
        {t.login_tokens_submit({ count: 1 })}
      </span>
    </div>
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
          name={COOKIE_EDITOR_NAME}
          target={CookieEditorGuideTarget.STORE_INSTALL}
          ring={ring(CookieEditorGuideTarget.STORE_INSTALL)}
          icon={cookieIcon}
        />
        {#if step === CookieEditorGuideStep.BROWSER_INSTALL}
          <GuideInstallPrompt
            name={COOKIE_EDITOR_NAME}
            note={t.cookie_tutorial_guide_install_permissions_note()}
            target={CookieEditorGuideTarget.BROWSER_ADD_EXTENSION}
            ring={ring(CookieEditorGuideTarget.BROWSER_ADD_EXTENSION)}
            icon={cookieIcon}
          />
        {/if}
      {:else}
        <GuideKickPage />
        {#if panelOpen}
          <!-- ! Cookie-Editor's own window, drawn from the toolbar icon. -->
          <div
            class="absolute top-1 right-3 w-64 rounded-lg border border-white/10 bg-(--guide-chrome) text-white shadow-lg"
          >
            <p
              class="flex items-center gap-2 border-b border-white/10 px-3 py-2 text-sm font-semibold"
            >
              {@render cookieIcon("size-4")}
              {COOKIE_EDITOR_NAME}
            </p>
            {#if step === CookieEditorGuideStep.PERMISSION}
              <div class="flex flex-col gap-2 p-3 text-xs">
                <p class="text-white/70">{t.cookie_tutorial_guide_no_permission()}</p>
                <p class="text-white/50">{t.cookie_tutorial_guide_request_permission_for()}</p>
                <div class="flex gap-2">
                  <span
                    class={`flex-1 rounded-md border border-primary px-2 py-1.5 text-center text-primary ${ring(
                      CookieEditorGuideTarget.PANEL_THIS_SITE,
                    )}`}
                    data-guide-target={CookieEditorGuideTarget.PANEL_THIS_SITE}
                  >
                    {t.cookie_tutorial_guide_this_site()}
                  </span>
                  <span class="flex-1 rounded-md border border-white/20 px-2 py-1.5 text-center">
                    {t.cookie_tutorial_guide_all_sites()}
                  </span>
                </div>
              </div>
            {:else}
              <div
                class="flex max-h-44 flex-col gap-0.5 overflow-y-auto [scrollbar-gutter:stable] p-2 text-xs"
                {@attach edgeFade}
              >
                <span class="mb-1 rounded-md bg-white/5 px-2 py-1 text-white/40">
                  {t.cookie_tutorial_guide_search_placeholder()}
                </span>
                {#each GUIDE_COOKIE_NAMES as name (name)}
                  {#if name === KICK_PROVIDER.sessionCookie && step === CookieEditorGuideStep.COPY}
                    <div
                      class={`flex flex-col gap-1 rounded-md bg-white/10 px-2 py-1.5 ${ring(
                        CookieEditorGuideTarget.COOKIE_VALUE,
                      )}`}
                      data-guide-target={CookieEditorGuideTarget.COOKIE_VALUE}
                      use:reveal
                    >
                      <span class="font-semibold">{name}</span>
                      <span class="text-white/50">{t.cookie_tutorial_guide_value_label()}</span>
                      <span class="truncate rounded-xs bg-black/30 px-1.5 py-1 font-mono">
                        {GUIDE_FAKE_SESSION_TOKEN}
                      </span>
                      {#if copied}
                        <span
                          class="self-end rounded-full bg-primary/20 px-2 py-0.5 text-[10px] text-primary"
                        >
                          {t.cookie_tutorial_guide_copied()}
                        </span>
                      {/if}
                    </div>
                  {:else if name === KICK_PROVIDER.sessionCookie}
                    <span
                      class={`rounded-md px-2 py-1 ${ring(CookieEditorGuideTarget.COOKIE_ROW)}`}
                      data-guide-target={CookieEditorGuideTarget.COOKIE_ROW}
                      use:reveal
                    >
                      {name}
                    </span>
                  {:else}
                    <span class="rounded-md px-2 py-1">{name}</span>
                  {/if}
                {/each}
              </div>
            {/if}
          </div>
        {/if}
        {#if showAllowPrompt}
          <!-- ! The browser's own prompt for the access Cookie-Editor asks. -->
          <div
            class="absolute top-1 right-3 w-64 rounded-lg border border-white/10 bg-(--guide-chrome) p-3 text-white shadow-lg"
          >
            <p class="flex items-center gap-2 text-xs text-white/70">
              {@render cookieIcon("size-4")}
              {t.cookie_tutorial_guide_access_permissions_note({ site: KICK_PROVIDER.site })}
            </p>
            <div class="mt-3 flex justify-end gap-2 text-xs">
              <span class="rounded-full border border-white/20 px-3 py-1">
                {t.cookie_tutorial_guide_decline()}
              </span>
              <span
                class={`rounded-full border border-primary px-3 py-1 text-primary ${ring(
                  CookieEditorGuideTarget.BROWSER_ALLOW,
                )}`}
                data-guide-target={CookieEditorGuideTarget.BROWSER_ALLOW}
              >
                {t.cookie_tutorial_guide_allow()}
              </span>
            </div>
          </div>
        {/if}
      {/if}
    </GuideBrowserFrame>

    <GuidePointer {stage} {selector} layout={[step, browser, done]} clickKey={done} {pressed} />
  </div>
{/if}
