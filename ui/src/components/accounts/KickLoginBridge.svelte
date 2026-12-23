<script lang="ts">
  import { isTauri } from "../../lib/api/tauri";
  import { DEMO_MODE } from "../../lib/demo/demo.constants";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { strong } from "../../lib/text.utils";
  import { secondClock } from "../../lib/time/clock.svelte";
  import { BadgeMeaning } from "../../lib/badge-meanings.constants";
  import { IconName } from "../../lib/icons.constants";
  import { installSources } from "../../lib/browsers/browsers.constants";
  import { MINER_CONNECT_STORES } from "../../lib/browsers/miner-connect.constants";
  import ActionButton from "../ui/ActionButton.svelte";
  import Badge from "../ui/Badge.svelte";
  import ExternalButton from "../ui/ExternalButton.svelte";
  import Notice from "../ui/Notice.svelte";
  import RichText from "../ui/RichText.svelte";
  import Spinner from "../ui/Spinner.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { NoticeTone } from "../ui/ui.constants";
  import TokenExtensionGuide from "../guide/TokenExtensionGuide.svelte";
  import BrowserLogos from "./BrowserLogos.svelte";

  type KickLoginBridgePropsType = {
    armed: boolean;
    deadline: string | null;
    arming: boolean;
    error: string | null;
    // ! The miner refused to open a session: it is reached over plain HTTP behind this page.
    plainBehind: boolean;
    // ! « Add with Miner Connect »: opens a one-time session, then kick.com with it.
    onconnect: () => void;
    // ! The session opening or waiting for the extension: the dialog's cross cancels it.
    busy: boolean;
  };

  let {
    armed,
    deadline,
    arming,
    error,
    plainBehind,
    onconnect,
    busy = $bindable(false),
  }: KickLoginBridgePropsType = $props();

  // ! A session travels in one click only where nobody on the way can read it: the desktop
  // window's own local server, or a page the browser holds for a secure context (HTTPS, or this
  // very computer), the miner's server checking the same (`Access::secure_transport`). The
  // remote access over Tailscale's plain address, a server or Home Assistant over plain HTTP on
  // the network: the token is pasted instead.
  const secureContext = isTauri() || window.isSecureContext;
  const oneClick = $derived(secureContext && !plainBehind);
  const copy = $derived(strong(t.extension_copy()));
  const offReasonId = $props.id();
  const recommendedId = `${offReasonId}-recommended`;

  // ! No countdown is shown: the clock only notices the session's end, which brings the button
  // back alone.
  const clock = secondClock(() => (armed && deadline ? Date.parse(deadline) : 0));
  const waiting = $derived(armed && deadline !== null && Date.parse(deadline) > clock.now);

  $effect(() => {
    busy = arming || waiting;
  });

  $effect(() => () => {
    busy = false;
  });

  const button = t.login_connect_button();
  const sources = installSources(MINER_CONNECT_STORES);
</script>

<div class="flex flex-col gap-3" aria-live="polite" data-one-click={oneClick}>
  <h3 class="text-sm font-semibold">{t.login_connect_title()}</h3>
  <p class="text-hint text-muted-foreground">
    <RichText text={t.login_connect_intro({ button: strong(button) })} />
  </p>

  <div class="flex flex-col items-start gap-2">
    {#each sources as source (source.url)}
      <ExternalButton
        url={source.url}
        label={source.label()}
        variant={ButtonVariant.OUTLINE}
        size={ButtonSize.SM}
      >
        {#snippet lead()}<BrowserLogos logos={source.logos} />{/snippet}
      </ExternalButton>
    {/each}
  </div>

  {#if oneClick && error}
    <p class="text-destructive" role="alert"><RichText text={error} /></p>
  {/if}
  <!-- ! « Recommended » as on the sites' sign-in page: on the button's top edge, over an opaque
  backing, never in its row. A way this page cannot use is not recommended. -->
  <div class="relative flex flex-col" data-recommended={oneClick}>
    <ActionButton
      icon={IconName.PLUS}
      label={button}
      busyLabel={button}
      busy={arming}
      disabled={!oneClick}
      describedby={oneClick ? recommendedId : offReasonId}
      variant={ButtonVariant.PRIMARY}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      onclick={onconnect}
    />
    {#if oneClick}
      <span
        id={recommendedId}
        class="pointer-events-none absolute end-3 -top-2.5 inline-flex rounded-md bg-popover"
      >
        <Badge text={t.login_recommended()} meaning={BadgeMeaning.SELECTED} />
      </span>
    {/if}
  </div>
  {#if !oneClick}
    <div id={offReasonId} data-one-click-off>
      <Notice
        tone={NoticeTone.WARNING}
        text={plainBehind
          ? t.login_connect_plain_behind({ copy })
          : t.login_connect_https_only({ copy })}
      />
    </div>
  {:else}
    {#if waiting && !arming}
      <p class="flex items-center gap-2 text-hint text-muted-foreground">
        <Spinner size={14} />
        <RichText text={t.login_connect_waiting()} />
      </p>
    {/if}
    {#if DEMO_MODE}
      <p class="text-hint text-muted-foreground">{t.login_demo_note()}</p>
    {/if}
  {/if}

  <TokenExtensionGuide />
</div>
