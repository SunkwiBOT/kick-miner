<script lang="ts">
  import { t } from "../../lib/i18n/i18n.svelte";
  import { siteHost } from "../../lib/site-account/site.utils";
  import { SIGNED_IN_TOAST_PROFILE_WAIT_MS } from "../../lib/site-account/site-account.constants";
  import { app } from "../../lib/state/app.svelte";
  import { ToastKind } from "../../lib/state/state.constants";
  import { toast } from "../../lib/state/toasts";
  import { strong } from "../../lib/text.utils";

  // ! A sign-in made here (`app.signedInToast`) is told once, with the account's name as soon as
  // the core has read it; a profile that never comes still lets the sign-in be told.
  const profile = $derived(app.snapshot?.site_account?.profile ?? null);

  const tell = (name: string | null): void => {
    app.signedInToast = false;
    toast(ToastKind.SUCCESS, t.account_signed_in_title(), {
      description: name
        ? t.account_signed_in_as({ domain: strong(siteHost()), accountName: strong(name) })
        : t.account_signed_in({ domain: strong(siteHost()) }),
    });
  };

  $effect(() => {
    if (!app.signedInToast) {
      return;
    }

    if (profile) {
      tell(profile.display_name);

      return;
    }

    const later = setTimeout(() => tell(null), SIGNED_IN_TOAST_PROFILE_WAIT_MS);

    return () => clearTimeout(later);
  });
</script>
