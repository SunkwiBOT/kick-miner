<script lang="ts">
  import { AccountConnectionKind } from "../../lib/bindings/AccountConnectionKind";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { siteHost } from "../../lib/site-account/site.utils";
  import { app } from "../../lib/state/app.svelte";
  import { AppSettingsSection } from "../../lib/state/routes.constants";
  import { openSettingsSection } from "../../lib/state/section-spy.svelte";
  import { Page } from "../../lib/state/state.constants";
  import { strong } from "../../lib/text.utils";
  import ErrorLogsLink from "../ui/ErrorLogsLink.svelte";
  import Notice from "../ui/Notice.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { NoticeTone } from "../ui/ui.constants";

  // ! Under « Show this account on » the product site: what keeps the app from reaching it, the
  // sign-in that fixes it, and the way to the app settings' section about it.
  const PROBLEMS: Partial<Record<AccountConnectionKind, (site: string) => string>> = {
    [AccountConnectionKind.UNREACHABLE]: (site) =>
      t.overview_site_unreachable({ site: strong(site) }),
    [AccountConnectionKind.REVOKED]: (site) => t.overview_site_revoked({ site: strong(site) }),
    [AccountConnectionKind.SIGNED_OUT]: (site) =>
      t.overview_site_signed_out({ site: strong(site) }),
  };

  const SIGN_INS: Partial<Record<AccountConnectionKind, () => string>> = {
    [AccountConnectionKind.REVOKED]: () => t.account_sign_in_again(),
    [AccountConnectionKind.SIGNED_OUT]: () => t.account_sign_in(),
  };

  // ! Signed out, the site being away changes nothing here: signing in is still what shows this
  // account there.
  const kind = $derived.by(() => {
    const connection = app.snapshot?.site_account.connection;

    return connection?.type === AccountConnectionKind.UNREACHABLE && !connection.signed_in
      ? AccountConnectionKind.SIGNED_OUT
      : (connection?.type as AccountConnectionKind | undefined);
  });
  const signIn = $derived(kind && SIGN_INS[kind]);
  const problem = $derived.by(() => {
    const text = kind ? PROBLEMS[kind] : undefined;

    return text ? text(siteHost()) : null;
  });
</script>

{#if problem}
  <div data-site-connection-notice>
    {#snippet logs()}<ErrorLogsLink accountId={null} />{/snippet}
    <Notice
      tone={NoticeTone.WARNING}
      text={problem}
      after={kind === AccountConnectionKind.UNREACHABLE ? logs : undefined}
    >
      {#snippet actions()}
        {#if signIn}
          <TextButton
            label={signIn()}
            icon={IconName.LOG_IN}
            variant={ButtonVariant.OUTLINE}
            size={ButtonSize.SM}
            type={ButtonType.BUTTON}
            disabled={false}
            onclick={() => (app.accountDialog = true)}
          />
        {/if}
        <TextButton
          label={t.overview_site_details()}
          icon={IconName.SETTINGS}
          variant={ButtonVariant.OUTLINE}
          size={ButtonSize.SM}
          type={ButtonType.BUTTON}
          disabled={false}
          onclick={() => openSettingsSection(Page.SETTINGS, AppSettingsSection.SITE)}
        />
      {/snippet}
    </Notice>
  </div>
{/if}
