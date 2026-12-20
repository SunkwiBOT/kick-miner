<script lang="ts">
  import { CommandName } from "../../lib/bindings/CommandName";
  import { DEMO_MODE } from "../../lib/demo/demo.constants";
  import { AccountSignInStatus } from "../../lib/bindings/AccountSignInStatus";
  import {
    isSignedIn,
    signInStatus,
    signInUrl,
    welcomeOpen,
  } from "../../lib/site-account/site-account.utils";
  import { siteHost } from "../../lib/site-account/site.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { app } from "../../lib/state/app.svelte";
  import { run } from "../../lib/state/session";
  import { strong } from "../../lib/text.utils";
  import { secondClock } from "../../lib/time/clock.svelte";
  import { PLATFORM_WELCOME, welcomeDone } from "../../platform/welcome";
  import AppLogo from "../ui/AppLogo.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import RichText from "../ui/RichText.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import { provideAddressTarget } from "../ui/address-target.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import AccountSignIn from "./AccountSignIn.svelte";
  import SiteBenefits from "./SiteBenefits.svelte";

  // ! The one site sign-in: the platform's first launch opens it by itself (`PLATFORM_WELCOME`),
  // the banner, the Settings and every other « Sign in » button open it (`app.accountDialog`).
  // Never in the demo, which has no site to sign in to.
  const view = $derived(app.snapshot?.site_account ?? null);

  const signIn = $derived(view?.sign_in ?? null);

  const clock = secondClock(() => (signIn ? Date.parse(signIn.expires_at) : 0));

  // ! From the code's request until it settles: a denied or expired code waits for nothing.
  const waiting = $derived(
    signIn === null || signInStatus(signIn, clock.now) === AccountSignInStatus.WAITING,
  );

  // ! Every address of the site written in the dialog opens the page of the waiting code, its code
  // filled in, as « Open the site » and the QR code do.
  provideAddressTarget(() => (signIn ? signInUrl(signIn, clock.now) : null));

  let welcomeClosed = $state(false);

  const welcoming = $derived(
    PLATFORM_WELCOME !== null &&
      !welcomeClosed &&
      app.snapshot !== null &&
      view !== null &&
      welcomeOpen(view.connection, welcomeDone(app.snapshot)),
  );

  const open = $derived(!DEMO_MODE && (welcoming || app.accountDialog));

  const endWelcome = (): void => {
    if (PLATFORM_WELCOME && app.snapshot && !welcomeDone(app.snapshot) && !welcomeClosed) {
      welcomeClosed = true;
      PLATFORM_WELCOME.dismiss();
    }
  };

  // ! Also while the code is still being asked for: the request then ends with nothing opened.
  const close = (): void => {
    app.accountDialog = false;
    endWelcome();
    void run({ command: CommandName.CANCEL_ACCOUNT_SIGN_IN });
  };

  // ! A sign-in made here ends the flow with a toast; one carried over by an update ends the
  // welcome unseen. The first account is then added from the Home page's empty list.
  let shown = false;

  $effect(() => {
    if (open) {
      shown = true;
    }

    if (!view || !isSignedIn(view.connection)) {
      return;
    }

    if (shown) {
      app.signedInToast = true;
      shown = false;
    }

    app.accountDialog = false;
    endWelcome();
  });
</script>

<Dialog
  {open}
  title={welcoming && PLATFORM_WELCOME ? PLATFORM_WELCOME.title() : t.account_sign_in_title()}
  wide={false}
  dismissible={true}
  dirty={false}
  busy={waiting}
  closeLabel={t.common_close()}
  onclose={close}
>
  <div class="flex items-start gap-3">
    <AppLogo class="size-12 shrink-0" />
    <div class="flex min-w-0 flex-col gap-2 text-sm text-muted-foreground">
      <p>
        <RichText
          text={welcoming && PLATFORM_WELCOME
            ? PLATFORM_WELCOME.intro()
            : t.account_sign_in_intro({ domain: strong(siteHost()) })}
        />
      </p>
      <p data-account-site-role>
        <RichText text={t.account_site_role({ domain: strong(siteHost()) })} />
      </p>
    </div>
  </div>
  <SiteBenefits />
  <AccountSignIn {signIn} />

  {#snippet footer()}
    <TextButton
      label={welcoming && PLATFORM_WELCOME ? PLATFORM_WELCOME.later() : t.common_cancel()}
      icon={IconName.X}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={false}
      onclick={close}
    />
  {/snippet}
</Dialog>
