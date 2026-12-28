<script lang="ts">
  import type { Snippet } from "svelte";

  import { ACCOUNT_TOKEN_NAME } from "../../../lib/browsers/account-token.constants";
  import { GUIDE_FAKE_LOGIN } from "../../../lib/guide/token-extension-guide.constants";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { IconName } from "../../../lib/icons.constants";
  import Icon from "../../ui/Icon.svelte";
  import GuideBone from "./GuideBone.svelte";

  // ! Account Token's popup on kick.com, signed in: a card per site, Kick's with the account, its
  // hidden token and « Copy », the button the pointer clicks (`copyTarget`, ringed by `copyRing`).
  // The extension itself is closed source (`docs/ACCOUNT-TOKEN.md`): this is a picture of it.
  type AccountTokenPopupPropsType = {
    copied: boolean;
    copyTarget: string;
    copyRing: string;
    icon: Snippet<[string]>;
  };

  let { copied, copyTarget, copyRing, icon }: AccountTokenPopupPropsType = $props();

  const TOKEN_DOTS = "•".repeat(32);
</script>

<div
  class="flex w-[23.75rem] flex-col gap-3 bg-(--guide-popup) p-4 text-sm text-white"
  data-account-token-popup
>
  <p class="flex items-center gap-2 text-base font-semibold">
    {@render icon("size-7")}
    {ACCOUNT_TOKEN_NAME}
  </p>

  <div class="flex items-center gap-3 rounded-lg border border-white/12 bg-white/4 px-4 py-3">
    <GuideBone class="size-5 shrink-0 rounded-sm bg-(--guide-twitch)" />
    <span class="font-semibold">Twitch</span>
    <GuideBone class="h-2 flex-1 bg-white/12" />
  </div>

  <div class="flex flex-col gap-3 rounded-lg border border-white/12 bg-white/4 p-4">
    <div class="flex items-center gap-3">
      <span
        class="grid size-10 shrink-0 place-items-center rounded-sm bg-white/12 text-base font-semibold"
      >
        {GUIDE_FAKE_LOGIN.charAt(0).toUpperCase()}
      </span>
      <span class="flex min-w-0 flex-1 flex-col">
        <span class="truncate font-semibold">{GUIDE_FAKE_LOGIN}</span>
        <span class="text-xs text-white/60">Kick</span>
      </span>
      <GuideBone class="size-5 shrink-0 rounded-sm bg-(--guide-kick-green)" />
    </div>
    <div class="overflow-hidden rounded-lg border border-white/12">
      <div
        class="flex items-center gap-1 border-b border-white/12 py-1.5 pr-1.5 pl-3 text-xs font-semibold text-white/70"
      >
        <span class="mr-auto truncate">{t.extension_token_label()}</span>
        <span class="inline-flex items-center gap-1 px-1.5 py-1">
          <Icon name={IconName.EYE} size={14} />{t.extension_show()}
        </span>
        <span
          class={`inline-flex items-center gap-1 px-1.5 py-1 ${copied ? "text-(--guide-kick-green)" : ""} ${copyRing}`}
          data-guide-target={copyTarget}
        >
          <Icon name={copied ? IconName.CHECK : IconName.COPY} size={14} />{t.extension_copy()}
        </span>
      </div>
      <p class="bg-black/40 px-3 py-2.5 font-mono text-xs">{TOKEN_DOTS}</p>
    </div>
    <p>{t.extension_token_hint()}</p>
  </div>
</div>
