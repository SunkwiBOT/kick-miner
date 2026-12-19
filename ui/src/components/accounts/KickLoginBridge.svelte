<script lang="ts">
  import { isTauri } from "../../lib/api/tauri";
  import { DEMO_MODE } from "../../lib/demo/demo.constants";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { code, strong } from "../../lib/text.utils";
  import { KICK_PROVIDER } from "../../../../miner-connect/protocol/providers/kick";
  import { secondClock } from "../../lib/time/clock.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { INSTALL_SOURCES } from "../../lib/browsers/browsers.constants";
  import ActionButton from "../ui/ActionButton.svelte";
  import ExternalButton from "../ui/ExternalButton.svelte";
  import Icon from "../ui/Icon.svelte";
  import RichText from "../ui/RichText.svelte";
  import Spinner from "../ui/Spinner.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import TokenExtensionGuide from "../guide/TokenExtensionGuide.svelte";
  import BrowserLogos from "./BrowserLogos.svelte";

  type KickLoginBridgePropsType = {
    armed: boolean;
    deadline: string | null;
    arming: boolean;
    error: string | null;
    // ! The miner refused to open a session: it is reached over plain HTTP behind this page.
    plainBehind: boolean;
    // ! The account sent was one already here: signed in again, no setup to show.
    completed: boolean;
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
    completed,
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

  // ! No countdown is shown: the clock only notices the session's end, which brings the button
  // back alone.
  const clock = secondClock(() => (armed && deadline ? Date.parse(deadline) : 0));
  const waiting = $derived(armed && deadline !== null && Date.parse(deadline) > clock.now);

  $effect(() => {
    busy = arming || (waiting && !completed);
  });

  $effect(() => () => {
    busy = false;
  });

  const button = t.login_connect_button();
  // ! The last way in, by hand: the session cookie Miner Connect reads, copied from the browser.
  const hints = [
    ...INSTALL_SOURCES.flatMap((source) => (source.hint ? [source.hint] : [])),
    () => t.login_connect_cookie_hint({ cookie: code(KICK_PROVIDER.sessionCookie) }),
  ];
</script>

<div class="flex flex-col gap-3" aria-live="polite">
  <h3 class="text-sm font-semibold">{t.login_connect_title()}</h3>
  <p class="text-hint text-muted-foreground" data-one-click={oneClick}>
    <RichText
      text={oneClick
        ? t.login_connect_intro({ button: strong(button) })
        : plainBehind
          ? t.login_connect_plain_behind({ copy })
          : t.login_connect_https_only({ copy })}
    />
  </p>

  <div class="flex flex-col items-start gap-2">
    {#each INSTALL_SOURCES as source (source.url)}
      <ExternalButton
        url={source.url}
        label={source.label()}
        variant={ButtonVariant.OUTLINE}
        size={ButtonSize.SM}
      >
        {#snippet lead()}<BrowserLogos logos={source.logos} />{/snippet}
      </ExternalButton>
    {/each}
    {#each hints as hint (hint)}
      <p class="text-hint text-muted-foreground">
        <RichText text={hint()} />
      </p>
    {/each}
  </div>

  {#if oneClick}
    {#if error}
      <p class="text-destructive" role="alert"><RichText text={error} /></p>
    {/if}
    <ActionButton
      icon={IconName.PLUS}
      label={button}
      busyLabel={button}
      busy={arming}
      disabled={false}
      variant={ButtonVariant.PRIMARY}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      onclick={onconnect}
    />
    {#if completed}
      <p class="flex items-center gap-2 text-success-foreground">
        <Icon name={IconName.CHECK} size={18} />
        {t.login_completed()}
      </p>
    {:else if waiting && !arming}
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
