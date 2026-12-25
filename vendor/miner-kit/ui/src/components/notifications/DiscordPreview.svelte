<script lang="ts">
  import { PictureExemption } from "../ui/picture.constants";
  import { cn } from "$lib/utils";
  import type { DiscordEmbedFieldType } from "../../lib/bindings/DiscordEmbedFieldType";
  import type { NotificationPreviewType } from "../../lib/bindings/NotificationPreviewType";
  import {
    discordSegments,
    mentionSegments,
    previewImage,
  } from "../../lib/notifications/preview.utils";
  import { PREVIEW_AVATAR_URL } from "../../lib/notifications/preview.constants";
  import ExternalAnchor from "../ui/ExternalAnchor.svelte";
  import PreviewText from "./PreviewText.svelte";
  import {
    DISCORD_APP_TAG,
    DISCORD_FIELD_COLUMNS,
    DISCORD_LINK_CLASSES,
  } from "./notifications.constants";
  import { embedColor, fieldRows, previewTime } from "./notifications.utils";

  type DiscordPreviewPropsType = { preview: NotificationPreviewType; locale: string };

  let { preview, locale }: DiscordPreviewPropsType = $props();

  const embed = $derived(preview.discord);
  const thumbnail = $derived(previewImage(embed.thumbnail?.url));
  const image = $derived(previewImage(embed.image?.url));
  const authorIcon = $derived(previewImage(embed.author?.icon_url, PREVIEW_AVATAR_URL));
  const footerIcon = $derived(previewImage(embed.footer?.icon_url, PREVIEW_AVATAR_URL));
  const avatar = $derived(previewImage(preview.avatar, PREVIEW_AVATAR_URL) ?? PREVIEW_AVATAR_URL);
  const time = $derived(embed.timestamp ? previewTime(locale, embed.timestamp) : null);
  const rows = $derived(fieldRows(embed.fields));
</script>

{#snippet field(item: DiscordEmbedFieldType, span: number)}
  <!-- ! Side by side only where they have room: Discord's phone app lists them one under the other. -->
  <div
    class="col-span-full min-w-0 @[12rem]:[grid-column:var(--field-span)]"
    style:--field-span={`span ${span} / span ${span}`}
  >
    <div class="mb-0.5 text-[0.875rem] leading-[1.125rem] font-semibold text-[#f2f3f5]">
      <PreviewText segments={discordSegments(item.name)} linkClass={DISCORD_LINK_CLASSES} />
    </div>
    <div class="text-[0.875rem] leading-[1.125rem] break-words whitespace-pre-line text-[#dbdee1]">
      <PreviewText segments={discordSegments(item.value)} linkClass={DISCORD_LINK_CLASSES} />
    </div>
  </div>
{/snippet}

<!-- ! Drawn like Discord's dark client: its sizes, colours and the embed's grid, never the page's theme;
a copy of Discord draws names as Discord does (`data-brand-exempt`). -->
<div
  data-brand-exempt
  class="flex gap-4 rounded-lg bg-[#313338] px-4 py-3 [font-family:'gg_sans','Noto_Sans',Helvetica,Arial,sans-serif] text-[#dbdee1]"
>
  <img
    data-picture-exempt={PictureExemption.MESSAGE_PREVIEW}
    class="size-10 shrink-0 rounded-full object-cover"
    src={avatar}
    alt=""
  />
  <div class="min-w-0 flex-1">
    <div class="flex flex-wrap items-center gap-x-1 leading-[1.375rem]">
      <span class="text-base font-medium text-[#f2f3f5]">{preview.username}</span>
      <span
        class="rounded-[3px] bg-[#5865f2] px-[0.275rem] text-[0.625rem] leading-[0.9375rem] font-semibold text-white"
      >
        {DISCORD_APP_TAG}
      </span>
      <time class="ms-1 text-xs text-[#949ba4]">{previewTime(locale, undefined)}</time>
    </div>
    {#if preview.content}
      <div class="text-base leading-[1.375rem] break-words">
        <PreviewText segments={mentionSegments(preview.content)} linkClass="" />
      </div>
    {/if}
    <div
      class={cn(
        "mt-0.5 grid max-w-[520px] rounded-[4px] border-s-4 bg-[#2b2d31] py-2 ps-3 pe-4",
        thumbnail !== null && "grid-cols-[minmax(0,1fr)_auto]",
      )}
      style:border-inline-start-color={embedColor(embed.color)}
    >
      <div class="min-w-0">
        {#if embed.author}
          <div class="mt-2 flex items-center gap-2">
            {#if authorIcon}<img
                data-picture-exempt={PictureExemption.MESSAGE_PREVIEW}
                class="size-6 rounded-full object-cover"
                src={authorIcon}
                alt=""
              />{/if}
            {#if embed.author.url}
              <ExternalAnchor
                url={embed.author.url}
                class="text-[0.875rem] font-semibold text-[#f2f3f5] hover:underline"
              >
                {embed.author.name}
              </ExternalAnchor>
            {:else}
              <span class="text-[0.875rem] font-semibold text-[#f2f3f5]">{embed.author.name}</span>
            {/if}
          </div>
        {/if}
        {#if embed.title}
          <div class="mt-2 text-base leading-[1.375rem] font-semibold">
            {#if embed.url}
              <ExternalAnchor url={embed.url} class="text-[#00a8fc] hover:underline">
                <PreviewText segments={discordSegments(embed.title)} linkClass="" />
              </ExternalAnchor>
            {:else}
              <span class="text-[#f2f3f5]">
                <PreviewText segments={discordSegments(embed.title)} linkClass="" />
              </span>
            {/if}
          </div>
        {/if}
        {#if embed.description}
          <div class="mt-2 text-[0.875rem] leading-[1.125rem] break-words whitespace-pre-line">
            <PreviewText
              segments={discordSegments(embed.description)}
              linkClass={DISCORD_LINK_CLASSES}
            />
          </div>
        {/if}
        {#if embed.fields.length > 0}
          <div class="@container mt-2">
            <div
              class="grid gap-y-2 @[12rem]:gap-x-2"
              style:grid-template-columns={`repeat(${DISCORD_FIELD_COLUMNS}, minmax(0, 1fr))`}
            >
              {#each rows as row, index (index)}
                {#each row as item, at (at)}
                  {@render field(item, DISCORD_FIELD_COLUMNS / row.length)}
                {/each}
              {/each}
            </div>
          </div>
        {/if}
      </div>
      {#if thumbnail}
        <img
          data-picture-exempt={PictureExemption.MESSAGE_PREVIEW}
          class="mt-2 ms-4 max-h-20 max-w-20 rounded-[4px] object-contain"
          src={thumbnail}
          alt=""
        />
      {/if}
      {#if image}
        <img
          data-picture-exempt={PictureExemption.MESSAGE_PREVIEW}
          class="col-span-full mt-4 max-h-[300px] max-w-full rounded-[4px] object-contain sm:max-w-[400px]"
          src={image}
          alt=""
        />
      {/if}
      {#if embed.footer || time}
        <div class="col-span-full mt-2 flex items-center gap-2 text-xs leading-4 text-[#dbdee1]">
          {#if footerIcon}<img
              data-picture-exempt={PictureExemption.MESSAGE_PREVIEW}
              class="size-5 rounded-full object-cover"
              src={footerIcon}
              alt=""
            />{/if}
          <span>
            {embed.footer?.text ?? ""}{#if embed.footer && time}<span class="mx-1">
                •
              </span>{/if}{#if time}<time>{time}</time>{/if}
          </span>
        </div>
      {/if}
    </div>
  </div>
</div>
