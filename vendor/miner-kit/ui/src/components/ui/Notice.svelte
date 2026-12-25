<script lang="ts">
  import type { Snippet } from "svelte";

  import { Alert, AlertDescription, AlertTitle } from "$lib/components/ui/alert";
  import { cn } from "$lib/utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import Icon from "./Icon.svelte";
  import IconButton from "./IconButton.svelte";
  import type { TextCategoryType, TextLinkType, TextPersonType } from "../../lib/text.utils";
  import RichText from "./RichText.svelte";
  import { ButtonSize, ButtonVariant } from "./button.constants";
  import {
    NOTICE_TONE_CLASSES,
    NOTICE_TONE_ICONS,
    NOTICE_TONE_ROLES,
    NoticeTone,
  } from "./ui.constants";

  type NoticePropsType = {
    tone: NoticeTone;
    // ! A short heading on the icon's line, the text under both.
    title?: string;
    // ! Instead of `text`, a body of several parts (paragraphs, a figure in a sentence).
    text?: string;
    body?: Snippet;
    // ! Where the text names another fix on the page (`linkMarker`): a link that goes there.
    links?: TextLinkType[];
    people?: TextPersonType[];
    categories?: TextCategoryType[];
    // ! What ends the sentence itself, such as a link: on its line, never pushed to the right.
    after?: Snippet;
    // ! Beside a one-line notice, at its end; under a titled one's text, from its start.
    actions?: Snippet;
    // ! A tip the user may close: its × at the top right, its « ? » then `NoticeHelp`.
    onclose?: () => void;
    // ! What its × does, when more than closing it here (« Don't ask again »).
    closeLabel?: string;
  };

  let {
    tone,
    title,
    text = "",
    body,
    links = [],
    people = [],
    categories = [],
    after,
    actions,
    onclose,
    closeLabel,
  }: NoticePropsType = $props();
</script>

{#snippet icon(className: string | false)}
  <span class={cn("shrink-0", className)}>
    <Icon name={NOTICE_TONE_ICONS[tone]} size={16} />
  </span>
{/snippet}

<!-- ! A box one line of its text tall: the × is centred on that line, however big. -->
{#snippet closeButton(className: string)}
  <span class={cn("flex h-[1lh] shrink-0 items-center", className)} data-notice-close>
    <IconButton
      icon={IconName.X}
      label={closeLabel ?? t.common_close()}
      busy={false}
      disabled={false}
      variant={ButtonVariant.GHOST}
      size={ButtonSize.SM}
      class="text-current"
      onclick={() => onclose?.()}
    />
  </span>
{/snippet}

<!-- ! Beside its icon at every width, a text too long for its actions sends them under it.
     A closable notice keeps its × on its first line, centred on it like its icon. Without a title,
     its actions sit on that line too where the notice is wide enough, under its text where it is
     narrow (its own width, whatever column it is in), the × never sent to a line of its own. -->
<Alert
  role={NOTICE_TONE_ROLES[tone]}
  class={cn(
    "flex gap-2.5",
    onclose ? "flex-wrap items-start" : actions || title ? "flex-wrap items-center" : "items-start",
    onclose && actions && !title && "@container/notice @md/notice:flex-nowrap",
    NOTICE_TONE_CLASSES[tone],
  )}
>
  {#if title && onclose}
    <div class="flex w-full items-start gap-2.5">
      <span class="flex h-[1lh] shrink-0 items-center">{@render icon(false)}</span>
      <AlertTitle class="min-w-0 flex-1 font-semibold text-current">
        <RichText text={title} />
      </AlertTitle>
      {@render closeButton("")}
    </div>
  {:else if title}
    <div class="flex w-full items-center gap-2.5">
      {@render icon(false)}
      <AlertTitle class="font-semibold text-current"><RichText text={title} /></AlertTitle>
    </div>
  {:else if onclose}
    <span class="flex h-[1lh] shrink-0 items-center text-hint">{@render icon(false)}</span>
  {:else}
    {@render icon(!actions && "mt-0.5")}
  {/if}
  <AlertDescription
    class={cn(
      "text-hint text-current",
      title
        ? "w-full"
        : onclose
          ? "min-w-0 flex-[1_1_0%]"
          : actions && "max-w-[calc(100%-1.625rem)] min-w-0 grow",
    )}
  >
    {#if body}{@render body()}{:else}<RichText
        {text}
        {links}
        {people}
        {categories}
      />{/if}{#if after}{" "}{@render after()}{/if}
  </AlertDescription>
  {#if actions}
    <div
      class={cn(
        "flex items-center gap-2",
        title
          ? "w-full flex-wrap"
          : onclose
            ? "order-last w-full flex-wrap text-hint @md/notice:order-none @md/notice:h-[1lh] @md/notice:w-auto @md/notice:shrink-0 @md/notice:flex-nowrap"
            : "ml-auto shrink-0",
      )}
      data-notice-actions
    >
      {@render actions()}
    </div>
  {/if}
  {#if onclose && !title}{@render closeButton("text-hint")}{/if}
</Alert>
