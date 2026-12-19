// ! Generic, host-agnostic contract: any host page serving the demo may set
// `window.__DEMO_LOCALE__` to its own interface language (a BCP 47 tag) so the demo opens in it.
import { matchLocale } from "../i18n/i18n.constants";
import type { ResolvedLanguageType } from "../i18n/i18n.constants";

declare global {
  // oxlint-disable-next-line typescript/consistent-type-definitions
  interface Window {
    __DEMO_LOCALE__?: string;
  }
}

// ! `null` without a host language, or with one the demo does not speak: the demo then follows the browser.
export const readDemoLocale = (): ResolvedLanguageType | null => {
  const tag = window.__DEMO_LOCALE__;

  return typeof tag === "string" ? matchLocale(tag) : null;
};
