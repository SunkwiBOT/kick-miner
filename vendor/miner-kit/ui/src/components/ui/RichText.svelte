<script lang="ts">
  import { shownName } from "../../lib/i18n/i18n.svelte";
  // ! Links come from code, never the text: every dynamic value goes through `strong`, `code` or `escapeEmphasis`.
  import {
    BrandTermKind,
    brandTerms,
    controlTerms,
    extensionTerm,
    shownLogos,
  } from "../../lib/brands/brand-terms.utils";
  import type { BrandType } from "../../lib/brands/brands.constants";
  import type { IconName } from "../../lib/icons.constants";
  import { BoxArtSize } from "../../lib/format.constants";
  import { boxArt } from "../../lib/format.utils";
  import {
    gluePunctuation,
    heldPunctuation,
    parseRichText,
    RichTextPartKind,
    type RichTextPartType,
    type TextCategoryType,
    type TextLinkType,
    type TextPersonType,
  } from "../../lib/text.utils";
  import Avatar from "./Avatar.svelte";
  import BrandLink from "./BrandLink.svelte";
  import BrandLogo from "./BrandLogo.svelte";
  import CategoryLink from "./CategoryLink.svelte";
  import ChannelLink from "./ChannelLink.svelte";
  import InlineCode from "./InlineCode.svelte";
  import PointsAmount from "./PointsAmount.svelte";
  import TextLink from "./TextLink.svelte";
  import Thumb from "./Thumb.svelte";
  import Value from "./Value.svelte";
  import { AvatarSize, PictureKind, ThumbSize } from "./picture.constants";
  import { LinkMark, LinkSize } from "./link.constants";
  import {
    INLINE_PICTURE_CLASSES,
    INLINE_PICTURE_END_GAP_CLASSES,
    INLINE_PICTURE_GAP_CLASSES,
    RAISED_CLASSES,
    VALUE_CLASSES,
  } from "./ui.constants";
  import { cn } from "$lib/utils";
  import { provideRunningText } from "./running-text.svelte";

  type RichTextPropsType = {
    text: string;
    links?: TextLinkType[];
    people?: TextPersonType[];
    categories?: TextCategoryType[];
    // ! A heading's text: our brands stay plain words, as no link may sit inside it.
    plain?: boolean;
    // ! A control's label, or the heading of the section it opens: each brand or service it names
    // shows its logo left of its name, never as a link.
    control?: boolean;
    // ! The icon the control leads with: a brand whose logo it is shows no second one by its name.
    lead?: IconName;
  };

  let {
    text,
    links = [],
    people = [],
    categories = [],
    plain = false,
    control = false,
    lead,
  }: RichTextPropsType = $props();

  provideRunningText();

  const parts = $derived(
    gluePunctuation(
      parseRichText(
        heldPunctuation(text),
        links,
        people,
        categories,
        control ? controlTerms : plain ? undefined : brandTerms,
      ),
    ),
  );

  const linkBrand = (link: TextLinkType): BrandType | undefined =>
    link.control
      ? controlTerms(link.label).flatMap((term) =>
          typeof term !== "string" && term.kind === BrandTermKind.BRAND ? [term.brand] : [],
        )[0]
      : undefined;

  const logos = $derived(
    control
      ? shownLogos(
          parts.map(({ part }) =>
            part.kind === RichTextPartKind.TERM && part.term.kind === BrandTermKind.BRAND
              ? part.term.brand
              : undefined,
          ),
          lead,
        )
      : [],
  );
</script>

{#snippet boxArtThumb(category: TextCategoryType)}
  <Thumb
    src={boxArt(category.art, BoxArtSize.ROW)}
    kind={category.kind ?? PictureKind.GAME}
    size={ThumbSize.INLINE}
    fallback={{ name: category.name }}
    color={category.color}
  />
{/snippet}

<!-- ! One part of the sentence; a link, a picture or a bold value is a box after which a line may
break, so the punctuation that follows it with no space comes in its `tail`, and the quotation mark
opening on it in its `head`, on the same line. -->
{#snippet partView(
  part: RichTextPartType,
  index: number,
)}{#if part.kind === RichTextPartKind.PERSON && part.person.channel}{@const channel =
      part.person.channel}<ChannelLink
      login={channel}
      name={part.person.name}
      avatar={part.person.avatar}
      size={AvatarSize.INLINE}
      mark={LinkMark.END}
    />{:else if part.kind === RichTextPartKind.PERSON}<span
      class={cn("inline-flex items-baseline align-baseline", INLINE_PICTURE_GAP_CLASSES)}
    >
      <span class={INLINE_PICTURE_CLASSES}>
        <Avatar url={part.person.avatar} name={part.person.name} size={AvatarSize.INLINE} />
      </span><strong class={VALUE_CLASSES}>
        {part.person.name}
      </strong>
    </span>{:else if part.kind === RichTextPartKind.CATEGORY && part.category.url}<span
      class={RAISED_CLASSES}
    >
      <CategoryLink
        name={part.category.name}
        art={part.category.art}
        url={part.category.url}
        mark={LinkMark.END}
      />
    </span>{:else if part.kind === RichTextPartKind.CATEGORY}<span
      class={cn("inline-flex items-baseline align-baseline", INLINE_PICTURE_GAP_CLASSES)}
    >
      <span class={INLINE_PICTURE_CLASSES}>{@render boxArtThumb(part.category)}</span><strong
        class={VALUE_CLASSES}
      >
        {shownName(part.category.name)}
      </strong>
    </span>{:else if part.kind === RichTextPartKind.LINK && part.link.picture}{@const picture =
      part.link.picture}<TextLink
      text={part.link.label}
      target={"url" in part.link ? { url: part.link.url, mark: LinkMark.END } : part.link}
      size={LinkSize.MD}
    >
      {#snippet lead()}<Thumb
          src={picture.url}
          kind={picture.kind}
          size={ThumbSize.INLINE}
          fallback={{ name: part.link.label }}
          color={picture.color}
        />{/snippet}
    </TextLink>{:else if part.kind === RichTextPartKind.LINK && linkBrand(part.link)}{@const brand =
      linkBrand(part.link)}<TextLink
      text={part.link.label}
      target={"url" in part.link ? { url: part.link.url, mark: LinkMark.END } : part.link}
      size={LinkSize.MD}
    >
      {#snippet lead()}{#if brand}<span class="contents" data-control-brand={brand.name}>
            <BrandLogo logo={brand.logo} />
          </span>{/if}{/snippet}
    </TextLink>{:else if part.kind === RichTextPartKind.LINK}<TextLink
      text={part.link.label}
      target={"url" in part.link
        ? {
            url: part.link.url,
            mark: LinkMark.END,
          }
        : part.link}
      size={LinkSize.MD}
    />{:else if part.kind === RichTextPartKind.TERM && control && part.term.kind === BrandTermKind.BRAND}<!--
      ! Inline, not a flex box: a browser names a control with a space after an inline flex box, so
      « Kick Alerts… » would be read « Kick Alerts … ».
    --><span
      class="whitespace-nowrap"
      data-control-brand={part.term.brand.name}
    >
      {#if logos[index]}<span class={cn(INLINE_PICTURE_CLASSES, INLINE_PICTURE_END_GAP_CLASSES)}>
          <BrandLogo logo={part.term.brand.logo} />
        </span>{/if}{part.term.text}
    </span>{:else if part.kind === RichTextPartKind.TERM}<BrandLink
      term={part.term}
      mark={LinkMark.END}
    />{:else if part.kind === RichTextPartKind.EXTENSION && (plain || control)}{part.text}{:else if part.kind === RichTextPartKind.EXTENSION}<BrandLink
      term={extensionTerm(part.text)}
      mark={LinkMark.END}
    />{:else if part.kind === RichTextPartKind.CODE}<InlineCode
      text={part.text}
    />{:else if part.kind === RichTextPartKind.POINTS}<PointsAmount
      text={part.text}
      login={part.login || undefined}
    />{:else if part.kind === RichTextPartKind.STRONG}<Value
      text={shownName(part.text)}
    />{:else if part.kind === RichTextPartKind.NAME}<span translate="no">
      {shownName(part.text)}
    </span>{:else}{shownName(part.text)}{/if}{/snippet}

<!-- ! One inline box: a flex parent (a tooltip, a row with an icon) keeps the sentence as one paragraph. -->
<span>
  {#each parts as { part, head, tail }, index (index)}{#if head || tail}<span
        class="whitespace-nowrap *:whitespace-normal"
      >
        {head}{@render partView(part, index)}{tail}
      </span>{:else}{@render partView(part, index)}{/if}{/each}
</span>
