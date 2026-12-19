<script lang="ts">
  import { PictureExemption } from "../ui/picture.constants";
  import type { NotificationPreviewType } from "../../lib/bindings/NotificationPreviewType";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { previewImage, telegramSegments } from "../../lib/notifications/preview.utils";
  import { PREVIEW_ATTACHMENT_URL } from "../../lib/notifications/preview.constants";
  import PreviewText from "./PreviewText.svelte";
  import { TELEGRAM_LINK_CLASSES } from "./notifications.constants";
  import { previewTime } from "./notifications.utils";

  type TelegramPreviewPropsType = { preview: NotificationPreviewType; locale: string };

  let { preview, locale }: TelegramPreviewPropsType = $props();

  const photo = $derived(previewImage(preview.telegram.photo));
  const segments = $derived(telegramSegments(preview.telegram.text));
</script>

<!-- ! Drawn like Telegram's night theme: the bot's chat, its bubble, the photo above its caption; a copy
of Telegram draws names as Telegram does (`data-brand-exempt`). -->
<div
  data-brand-exempt
  class="overflow-hidden rounded-lg bg-[#0e1621] [font-family:Roboto,-apple-system,'Segoe_UI',Helvetica,Arial,sans-serif] text-[#f5f5f5]"
>
  <div class="flex items-center gap-3 bg-[#17212b] px-4 py-2">
    <img
      data-picture-exempt={PictureExemption.MESSAGE_PREVIEW}
      class="size-10 rounded-full"
      src={PREVIEW_ATTACHMENT_URL}
      alt=""
    />
    <div class="min-w-0">
      <div class="truncate text-[0.9375rem] font-medium">{preview.app_name}</div>
      <div class="text-[0.8125rem] text-[#708499]">{t.notify_preview_telegram_bot()}</div>
    </div>
  </div>
  <div class="px-3 py-4">
    <div
      class="w-fit max-w-[min(420px,100%)] overflow-hidden rounded-xl rounded-bl-[4px] bg-[#182533] text-[0.9375rem] leading-[1.3]"
    >
      {#if photo}<img
          data-picture-exempt={PictureExemption.MESSAGE_PREVIEW}
          class="block max-h-80 w-full object-cover"
          src={photo}
          alt=""
        />{/if}
      <div class="px-3 pt-1.5 pb-1.5 break-words whitespace-pre-wrap">
        <PreviewText {segments} linkClass={TELEGRAM_LINK_CLASSES} /><time
          class="float-right ms-3 mt-1.5 text-xs leading-none text-[#6d7f8f]"
        >
          {previewTime(locale, undefined)}
        </time>
      </div>
    </div>
  </div>
</div>
