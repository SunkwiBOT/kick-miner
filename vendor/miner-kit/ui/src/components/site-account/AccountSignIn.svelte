<script lang="ts">
  import { PictureExemption } from "../ui/picture.constants";
  import { onMount, untrack } from "svelte";

  import { renderSVG } from "uqr";

  import { startAccountSignIn } from "../../lib/api/client";
  import { AccountSignInStatus } from "../../lib/bindings/AccountSignInStatus";
  import type { AccountSignInType } from "../../lib/bindings/AccountSignInType";
  import type { ErrorApiMessage } from "../../lib/bindings/ErrorApiMessage";
  import { signInStatus, signInUrl } from "../../lib/site-account/site-account.utils";
  import { describeCode, describeError } from "../../lib/errors/errors.utils";
  import { countdown } from "../../lib/format.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { siteHost } from "../../lib/site-account/site.utils";
  import { refresh } from "../../lib/state/session";
  import { strong } from "../../lib/text.utils";
  import { secondClock } from "../../lib/time/clock.svelte";
  import ActionButton from "../ui/ActionButton.svelte";
  import CopyButton from "../ui/CopyButton.svelte";
  import ExternalButton from "../ui/ExternalButton.svelte";
  import RichText from "../ui/RichText.svelte";
  import Spinner from "../ui/Spinner.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { CopyLayout } from "../ui/ui.constants";

  type AccountSignInPropsType = { signIn: AccountSignInType<ErrorApiMessage> | null };

  let { signIn }: AccountSignInPropsType = $props();

  const clock = secondClock(() => (signIn ? Date.parse(signIn.expires_at) : 0));

  const status = $derived(signIn ? signInStatus(signIn, clock.now) : null);

  const resumed = untrack(() => status === AccountSignInStatus.WAITING);

  // ! The QR code encodes the same completed verification URL `ExternalButton` opens, so
  // scanning it signs in on the phone directly, no code to type.
  const qrUrl = $derived(signIn ? signInUrl(signIn, clock.now) : null);

  const qrDataUrl = $derived(
    qrUrl
      ? `data:image/svg+xml,${encodeURIComponent(renderSVG(qrUrl, { border: 1, ecc: "M" }))}`
      : null,
  );

  let starting = $state(!resumed);
  let startError = $state<string | null>(null);

  const start = async (): Promise<void> => {
    starting = true;
    startError = null;

    try {
      await startAccountSignIn();
      await refresh();
    } catch (e: unknown) {
      startError = describeError(e);
    } finally {
      starting = false;
    }
  };

  // ! A code still waiting (another tab, a reload) is shown again; a settled one gives way to a new code.
  onMount(() => {
    if (!resumed) {
      void start();
    }
  });

  const verificationAddress = (uri: string): string => uri.replace(/^https?:\/\//, "");

  const failure = $derived.by(() => {
    switch (status) {
      case AccountSignInStatus.DENIED:
        return t.account_sign_in_denied({ domain: strong(siteHost()) });
      case AccountSignInStatus.EXPIRED:
        return t.account_sign_in_expired();
      case AccountSignInStatus.FAILED:
        return signIn?.problem ? describeCode(signIn.problem) : t.account_sign_in_failed();
      default:
        return null;
    }
  });
</script>

{#snippet retry(label: string, icon: IconName, variant: ButtonVariant)}
  <ActionButton
    {icon}
    {label}
    busyLabel={t.account_sign_in_starting()}
    busy={starting}
    disabled={false}
    {variant}
    size={ButtonSize.MD}
    type={ButtonType.BUTTON}
    class="self-start"
    onclick={start}
  />
{/snippet}

<div class="flex flex-col gap-3" data-account-sign-in>
  {#if startError}
    <p class="text-sm text-destructive" role="alert">
      <RichText text={startError} />
    </p>
    {@render retry(t.account_sign_in_retry(), IconName.REFRESH, ButtonVariant.OUTLINE)}
  {:else if starting}
    <p class="flex items-center gap-2 text-hint text-muted-foreground">
      <Spinner size={16} />
      {t.account_sign_in_starting()}
    </p>
  {:else if signIn && qrUrl}
    <p class="text-sm text-muted-foreground">
      <RichText text={t.account_sign_in_step({ domain: strong(siteHost()) })} />
    </p>
    <div
      class="flex flex-wrap items-center justify-between gap-3 rounded-lg border bg-muted/40 px-4 py-3"
    >
      <span
        class="font-mono text-3xl font-semibold tracking-[0.15em] select-all max-sm:text-2xl"
        data-account-code
      >
        {signIn.user_code}
      </span>
      <CopyButton
        text={() => signIn?.user_code ?? ""}
        label={t.account_sign_in_copy_code()}
        copiedLabel={t.common_copied()}
        layout={CopyLayout.LABELLED}
        size={ButtonSize.MD}
      />
    </div>
    <ExternalButton
      url={qrUrl}
      label={t.account_sign_in_open()}
      variant={ButtonVariant.PRIMARY}
      size={ButtonSize.MD}
      icon={IconName.LOG_IN}
      class="self-start"
    />
    <p class="text-hint text-muted-foreground">
      <RichText
        text={t.account_sign_in_elsewhere({
          verificationAddress: strong(verificationAddress(signIn.verification_uri)),
        })}
      />
    </p>
    {#if qrDataUrl}
      <div class="flex items-center gap-3">
        <img
          data-picture-exempt={PictureExemption.QR_CODE}
          alt={qrUrl}
          class="size-24 shrink-0 rounded-lg border select-none"
          draggable="false"
          height="96"
          src={qrDataUrl}
          width="96"
        />
        <p class="text-hint text-muted-foreground">{t.account_sign_in_qr_hint()}</p>
      </div>
    {/if}
    <p
      class="flex items-center gap-2 text-hint text-muted-foreground tabular-nums"
      aria-live="polite"
    >
      <Spinner size={14} />
      <RichText
        text={t.account_sign_in_waiting({
          remainingTime: strong(countdown(Date.parse(signIn.expires_at) - clock.now)),
        })}
      />
    </p>
  {:else if failure}
    <p class="text-sm text-destructive" role="alert">
      <RichText text={failure} />
    </p>
    {@render retry(t.account_sign_in_retry(), IconName.REFRESH, ButtonVariant.OUTLINE)}
  {:else}
    {@render retry(t.account_sign_in(), IconName.LOG_IN, ButtonVariant.PRIMARY)}
  {/if}
</div>
