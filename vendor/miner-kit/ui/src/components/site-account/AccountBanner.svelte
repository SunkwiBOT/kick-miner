<script lang="ts">
  import { AccountConnectionKind } from "../../lib/bindings/AccountConnectionKind";
  import { DEMO_MODE } from "../../lib/demo/demo.constants";
  import { AccountBannerKind } from "../../lib/site-account/site-account.constants";
  import { accountBanner } from "../../lib/site-account/site-account.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { siteHost } from "../../lib/site-account/site.utils";
  import { app } from "../../lib/state/app.svelte";
  import { strong } from "../../lib/text.utils";
  import { formatClock, formatDate } from "../../lib/time/time.utils";
  import ErrorLogsLink from "../ui/ErrorLogsLink.svelte";
  import Icon from "../ui/Icon.svelte";
  import RichText from "../ui/RichText.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import SiteAboutDialog from "./SiteAboutDialog.svelte";
  import { NOTICE_TONE_CLASSES, NoticeTone } from "../ui/ui.constants";

  const connection = $derived(app.snapshot?.site_account.connection ?? null);

  // ! The demo has no site to sign in to: never a banner that offers it.
  const banner = $derived.by(() => {
    const kind = connection ? accountBanner(connection) : null;

    return DEMO_MODE && kind !== AccountBannerKind.UNREACHABLE ? null : kind;
  });

  const signInLabel = $derived(
    banner === AccountBannerKind.DISCONNECTED ? t.account_sign_in_again() : t.account_sign_in(),
  );
  let about = $state(false);

  const signIn = (): void => {
    app.accountDialog = true;
  };

  const unreachableText = $derived.by(() => {
    const domain = strong(siteHost());
    const catalogueAt =
      connection?.type === AccountConnectionKind.UNREACHABLE
        ? (connection.last_catalogue_at ?? null)
        : null;

    return catalogueAt
      ? t.account_banner_unreachable({
          domain,
          catalogueDate: strong(formatDate(catalogueAt, true)),
          catalogueTime: strong(formatClock(catalogueAt)),
        })
      : t.account_banner_unreachable_no_catalogue({ domain });
  });
</script>

<!-- ! One line and its buttons (wrapped under it when narrow): what signing in brings stands behind
« More info », in the sign-in dialog and in the Settings. -->
{#if banner === AccountBannerKind.SIGN_IN || banner === AccountBannerKind.DISCONNECTED}
  <div
    role="status"
    class={[
      "flex flex-wrap items-center gap-x-3 gap-y-1.5 border-b px-6 py-1.5 max-md:px-3",
      NOTICE_TONE_CLASSES[
        banner === AccountBannerKind.DISCONNECTED ? NoticeTone.WARNING : NoticeTone.INFO
      ],
    ]}
    data-account-banner={banner}
  >
    <Icon
      name={banner === AccountBannerKind.DISCONNECTED ? IconName.ALERT : IconName.LOG_IN}
      size={16}
    />
    <!-- ! Too narrow for its buttons, the line keeps the whole width and they go under it. -->
    <span class="min-w-[min(100%,16rem)] flex-1 text-sm">
      <RichText
        text={banner === AccountBannerKind.DISCONNECTED
          ? t.account_banner_disconnected({ domain: strong(siteHost()) })
          : t.account_banner_signed_out({ domain: strong(siteHost()) })}
      />
    </span>
    <div class="flex flex-wrap items-center gap-2 max-md:pl-4.5">
      <TextButton
        label={t.overview_more_info()}
        icon={IconName.HELP}
        variant={ButtonVariant.GHOST}
        size={ButtonSize.SM}
        type={ButtonType.BUTTON}
        disabled={false}
        onclick={() => (about = true)}
      />
      <TextButton
        label={signInLabel}
        icon={IconName.LOG_IN}
        variant={ButtonVariant.OUTLINE}
        size={ButtonSize.SM}
        type={ButtonType.BUTTON}
        disabled={false}
        onclick={signIn}
      />
    </div>
  </div>
{:else if banner === AccountBannerKind.UNREACHABLE}
  <div
    role="status"
    class="flex items-center gap-2 border-b bg-muted/60 px-6 py-1.5 text-hint text-muted-foreground max-md:px-3"
    data-account-banner={banner}
  >
    <Icon name={IconName.CLOUD_OFF} size={14} />
    <span class="min-w-0">
      <RichText text={unreachableText} />{" "}<ErrorLogsLink accountId={null} />
    </span>
  </div>
{/if}
<!-- ! Whatever the banner becomes meanwhile: the window stays until the user closes it. -->
<SiteAboutDialog open={about} {signInLabel} onsignin={signIn} onclose={() => (about = false)} />
