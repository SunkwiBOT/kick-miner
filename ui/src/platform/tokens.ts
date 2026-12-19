import type { Component } from "svelte";

import TokenPasteHelp from "../components/accounts/TokenPasteHelp.svelte";
import type { TokenCheckType } from "../lib/bindings/TokenCheckType";
import { t } from "../lib/i18n/i18n.svelte";
import { strong } from "../lib/text.utils";

// ! Kick's check finds nothing to warn about: a token it accepts is a token the miner can use.
export const tokenCheckNote: (check: TokenCheckType) => string | null = () => null;

// ! Pasting tokens is Kick Miner's way in beside « Add with Miner Connect »: the field says where
// a token comes from.
export const TOKEN_PASTE_INTRO: (() => string) | null = () =>
  t.login_paste_intro({ copy: strong(t.extension_copy()) });

// ! Why the token stays on this machine, under the paste field.
export const PLATFORM_TOKEN_PASTE_HELP: Component[] = [TokenPasteHelp];
