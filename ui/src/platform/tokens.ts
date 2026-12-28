import type { Component } from "svelte";

import TokenPasteHelp from "../components/accounts/TokenPasteHelp.svelte";
import type { TokenCheckType } from "../lib/bindings/TokenCheckType";

// ! Kick's check finds nothing to warn about: a token it accepts is a token the miner can use.
export const tokenCheckNote: (check: TokenCheckType) => string | null = () => null;

// ! The two ways to copy the token stand above the paste field (`LoginDialog`), each with its words.
export const TOKEN_PASTE_INTRO: (() => string) | null = null;

// ! Why the token stays on this machine, under the paste field.
export const PLATFORM_TOKEN_PASTE_HELP: Component[] = [TokenPasteHelp];
