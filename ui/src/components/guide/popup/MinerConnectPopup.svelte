<script lang="ts">
  import type { Snippet } from "svelte";
  import CopyIcon from "@lucide/svelte/icons/copy";
  import EyeIcon from "@lucide/svelte/icons/eye";
  import SendIcon from "@lucide/svelte/icons/send";
  import XIcon from "@lucide/svelte/icons/x";

  import { cn } from "$lib/utils";
  import { ButtonSize, ButtonVariant } from "../../ui/button.constants";
  import { PictureExemption } from "../../ui/picture.constants";
  import iconUrl from "../../../../../miner-connect/icon.svg";
  import type { HandoffType } from "../../../../../miner-connect/protocol/handoff";
  import type { ProviderType } from "../../../../../miner-connect/protocol/providers/provider";
  import { SEND_RESULTS, Tone } from "../../../../../miner-connect/send-results";
  import { ExtensionText, textVariables, type TextType } from "../../../../../miner-connect/texts";
  import type { SendResult } from "../../../../../miner-connect/protocol/miner-client";
  import PopupButton from "./PopupButton.svelte";
  import RichLine from "./RichLine.svelte";

  // ! The add-account guide's drawing of Miner Connect's popup on kick.com, signed in with a
  // session from the miner: where it goes, the token in its code pane, « Send », then the answer.
  // The extension itself is closed source (`docs/MINER-CONNECT.md`): this is a picture of it, in
  // the miner's own words. `highlight` rings the control the guide's pointer rests on; `miner`
  // draws the miner's name in a sentence.
  type MinerConnectPopupPropsType = {
    text: TextType;
    provider: ProviderType;
    handoff: HandoffType;
    result: SendResult | null;
    highlight: string | null;
    miner: Snippet;
  };

  let { text, provider, handoff, result, highlight, miner }: MinerConnectPopupPropsType = $props();

  const TOKEN_DOTS = "•".repeat(32);
  const TONE_CLASSES: Record<Tone, string> = {
    [Tone.SUCCESS]: "text-success-foreground",
    [Tone.ERROR]: "text-destructive",
  };

  const ring = (action: string): string =>
    highlight === action ? "outline-2 outline-offset-2 outline-primary" : "";

  const variables = $derived(textVariables(provider, handoff.origin));
  const answer = $derived(result === null ? null : SEND_RESULTS[result]);
</script>

{#snippet sentence(key: ExtensionText, classes: string)}
  <p class={classes}>
    <RichLine sentence={text(key, variables)} minerName={provider.minerName} {miner} />
  </p>
{/snippet}

<div class="flex w-[22.5rem] flex-col gap-3 bg-background p-4 text-foreground">
  <header class="flex items-center gap-2">
    <img
      data-picture-exempt={PictureExemption.LOGO}
      class="size-6 shrink-0 [image-rendering:pixelated]"
      src={iconUrl}
      alt=""
    />
    <span class="truncate text-sm font-semibold">{text(ExtensionText.NAME)}</span>
  </header>

  <div class="flex flex-col gap-2" data-handoff={handoff.origin}>
    {@render sentence(ExtensionText.HANDOFF_QUESTION, "text-sm break-words")}
    {#if answer === null || !answer.spent}
      {@render sentence(ExtensionText.HANDOFF_CHECK, "text-xs text-muted-foreground")}
    {/if}
  </div>

  <figure class="m-0 overflow-hidden rounded-lg border bg-muted/40">
    <figcaption
      class="flex min-h-9 items-center gap-1 border-b bg-card py-1 pr-1.5 pl-3 text-xs font-semibold text-muted-foreground"
    >
      <span class="mr-auto truncate">{text(ExtensionText.TOKEN_LABEL, variables)}</span>
      <span class="inline-flex items-center gap-1 px-1.5" data-action="reveal">
        <EyeIcon size={14} />{text(ExtensionText.SHOW)}
      </span>
      <span class="inline-flex items-center gap-1 px-1.5" data-action="copy">
        <CopyIcon size={14} />{text(ExtensionText.COPY)}
      </span>
    </figcaption>
    <pre
      class="m-0 overflow-hidden px-3 py-2.5 font-mono text-xs"
      data-action="token">{TOKEN_DOTS}</pre>
  </figure>

  {#if answer === null || !answer.spent}
    <div class="grid grid-cols-[1fr_auto] gap-2">
      <PopupButton
        label={text(ExtensionText.SEND, variables)}
        icon={SendIcon}
        action="send"
        variant={ButtonVariant.PRIMARY}
        size={ButtonSize.MD}
        class={ring("send")}
      />
      <PopupButton
        label={text(ExtensionText.CANCEL)}
        icon={XIcon}
        action="cancel"
        variant={ButtonVariant.OUTLINE}
        size={ButtonSize.MD}
      />
    </div>
  {/if}
  {#if answer !== null && result !== null}
    <p class={cn("text-sm", TONE_CLASSES[answer.tone])} role="status" data-result={result}>
      <RichLine sentence={text(answer.text, variables)} minerName={provider.minerName} {miner} />
    </p>
  {/if}
  {@render sentence(ExtensionText.TOKEN_HINT, "text-xs text-muted-foreground")}
</div>
