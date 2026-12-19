import type { SnapshotType } from "../lib/bindings/SnapshotType";
import { CommandName } from "../lib/bindings/CommandName";
import { t } from "../lib/i18n/i18n.svelte";
import { siteHost } from "../lib/site-account/site.utils";
import { run } from "../lib/state/session";
import { strong } from "../lib/text.utils";
import type { PlatformWelcomeType } from "../lib/site-account/site-account.types";

export const welcomeDone = (snapshot: SnapshotType): boolean => snapshot.welcome_done;

// ! The first launch opens the site sign-in itself, with this title and sentence; « Later » ends it
// for good, as a sign-in does.
export const PLATFORM_WELCOME: PlatformWelcomeType | null = {
  title: () => t.welcome_title(),
  intro: () => t.welcome_sign_in_optional_text({ domain: strong(siteHost()) }),
  later: () => t.welcome_later(),
  dismiss: () => {
    void run({ command: CommandName.DISMISS_WELCOME });
  },
};

// ! The kick-alerts.com sign-in brings the shared list only.
export const PLATFORM_SITE_BENEFITS: (() => string)[] = [];
