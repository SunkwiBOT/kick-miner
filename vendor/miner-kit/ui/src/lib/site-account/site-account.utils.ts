import { AccountConnectionKind } from "../bindings/AccountConnectionKind";
import type { AccountConnectionType } from "../bindings/AccountConnectionType";
import { AccountSignInStatus } from "../bindings/AccountSignInStatus";
import type { AccountSignInType } from "../bindings/AccountSignInType";
import type { ErrorApiMessage } from "../bindings/ErrorApiMessage";
import { t } from "../i18n/i18n.svelte";
import { siteHost } from "./site.utils";
import { EXTENSION_MARK, strong } from "../text.utils";
import { PLATFORM_SITE_BENEFITS } from "../../platform/welcome";
import { MINUTE_MS, SECOND_MS } from "../time/time.constants";
import { AccountBannerKind } from "./site-account.constants";

// ! Unreachable keeps the sign-in it had: only the site is away.
export const isSignedIn = (connection: AccountConnectionType): boolean =>
  connection.type === AccountConnectionKind.CONNECTED ||
  (connection.type === AccountConnectionKind.UNREACHABLE && connection.signed_in);

// ! The sign-in is optional, yet a banner stays while it is missing (what it brings, and its
// button), and turns orange once it must be made again.
export const accountBanner = (connection: AccountConnectionType): AccountBannerKind | null => {
  // ! The tag read as its enum, so every kind is answered.
  switch (connection.type as AccountConnectionKind) {
    case AccountConnectionKind.REVOKED:
      return AccountBannerKind.DISCONNECTED;
    case AccountConnectionKind.SIGNED_OUT:
      return AccountBannerKind.SIGN_IN;
    case AccountConnectionKind.UNREACHABLE:
      return AccountBannerKind.UNREACHABLE;
    case AccountConnectionKind.CONNECTED:
    case AccountConnectionKind.UNAVAILABLE:
      return null;
  }
};

// ! The welcome offers the sign-in only: once signed in (here, or carried over by an update), it
// is done, the sign-in told by a toast and the first account added from the Home page.
export const welcomeOpen = (connection: AccountConnectionType, welcomeDone: boolean): boolean =>
  !welcomeDone && connection.type !== AccountConnectionKind.UNAVAILABLE && !isSignedIn(connection);

// ! A code past its expiry shows expired at once, before the core's next poll says so.
export const signInStatus = (
  signIn: AccountSignInType<ErrorApiMessage>,
  now: number,
): AccountSignInStatus =>
  signIn.status === AccountSignInStatus.WAITING && Date.parse(signIn.expires_at) <= now
    ? AccountSignInStatus.EXPIRED
    : signIn.status;

// ! Where a waiting code is entered: the site's page with the code filled in when the site gives it
// (`verification_uri_complete`), the bare page otherwise; `null` once the code is no longer waiting.
export const signInUrl = (
  signIn: AccountSignInType<ErrorApiMessage>,
  now: number,
): string | null =>
  signInStatus(signIn, now) === AccountSignInStatus.WAITING
    ? (signIn.verification_uri_complete ?? signIn.verification_uri)
    : null;

export const minutesOf = (seconds: number): number => Math.round((seconds * SECOND_MS) / MINUTE_MS);

// ! The catalogue at the miner's own pace (`cadence` seconds), set against the slower one it reads
// it at now (`interval`, the API's anonymous allowance once it gave one).
const catalogueBenefit = (cadence: number, interval: number): string => {
  const minutes = minutesOf(cadence);
  const anonymousMinutes = minutesOf(interval);

  return anonymousMinutes > minutes
    ? t.account_benefit_catalogue_faster({
        minutes: strong(minutes),
        anonymousMinutes: strong(anonymousMinutes),
      })
    : t.account_benefit_catalogue({ minutes: strong(minutes) });
};

// ! What signing in brings, in the order the banner and the welcome list it: the catalogue, the
// platform's own extras, what the site shows, then that it all goes in one click.
export const siteBenefits = (cadence: number, interval: number): string[] => [
  catalogueBenefit(cadence, interval),
  ...PLATFORM_SITE_BENEFITS.map((benefit) => benefit()),
  t.account_benefit_stats({ domain: strong(siteHost()) }),
  t.account_benefit_status({ extension: EXTENSION_MARK }),
  t.account_benefit_notifications({ extension: EXTENSION_MARK }),
  t.account_benefit_delete(),
];
