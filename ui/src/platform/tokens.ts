import type { Component } from "svelte";

import TokenPasteHelp from "../components/accounts/TokenPasteHelp.svelte";
import type { TokenCheckType } from "../lib/bindings/TokenCheckType";
import { t } from "../lib/i18n/i18n.svelte";
import { code } from "../lib/text.utils";
import { KICK_PROVIDER } from "../../../miner-connect/protocol/providers/kick";

// ! Kick's check finds nothing to warn about: a token it accepts is a token the miner can use.
export const tokenCheckNote: (check: TokenCheckType) => string | null = () => null;

// ! The token pasted is Kick Miner's way in beside « Add with Miner Connect »: the field says
// Cookie-Editor copies it.
export const TOKEN_PASTE_INTRO: (() => string) | null = () =>
  t.cookie_tutorial_intro({ cookie: code(KICK_PROVIDER.sessionCookie) });

// ! Cookie-Editor's stores and its step-by-step guide, and why the token stays on this machine,
// under the paste field.
export const PLATFORM_TOKEN_PASTE_HELP: Component[] = [TokenPasteHelp];
