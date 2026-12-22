<script lang="ts">
  import { t } from "../../lib/i18n/i18n.svelte";
  import { code } from "../../lib/text.utils";
  import Dialog from "../ui/Dialog.svelte";
  import KeyCombo from "../ui/KeyCombo.svelte";
  import RichText from "../ui/RichText.svelte";
  import { EMOJI_SHORTCUTS, EmojiShortcutNote } from "./notifications.constants";

  type EmojiHelpDialogPropsType = { open: boolean; onclose: () => void };

  let { open, onclose }: EmojiHelpDialogPropsType = $props();

  const NOTES: Record<EmojiShortcutNote, () => string> = {
    [EmojiShortcutNote.GNOME]: () =>
      t.notify_emoji_gnome_note({ space: code(t.notify_key_space()), gtk: code("Ctrl + .") }),
    [EmojiShortcutNote.KDE]: () => t.notify_emoji_kde_note({ paste: code("Ctrl + V") }),
  };
</script>

<!-- ! No emoji list of its own: the system's panel writes into the field, in every language. -->
<Dialog
  {open}
  title={t.notify_emoji_title()}
  wide={false}
  dismissible={true}
  dirty={false}
  busy={false}
  closeLabel={t.common_close()}
  {onclose}
>
  <p class="text-sm text-muted-foreground">{t.notify_emoji_intro()}</p>
  <dl class="mt-3 flex flex-col divide-y text-sm">
    {#each EMOJI_SHORTCUTS as shortcut (shortcut.system)}
      <div class="flex flex-col gap-1.5 py-2.5 sm:flex-row sm:items-baseline sm:gap-4">
        <dt class="font-medium sm:w-36 sm:shrink-0">{shortcut.system}</dt>
        <dd class="flex min-w-0 flex-col gap-1">
          <span class="flex flex-wrap items-center gap-x-2 gap-y-1">
            {#each shortcut.keys as combination, index (index)}
              {#if index > 0}<span class="text-muted-foreground">{t.notify_emoji_or()}</span>{/if}
              <KeyCombo keys={combination} />
            {/each}
          </span>
          {#if shortcut.note}
            <span class="text-hint text-muted-foreground">
              <RichText text={NOTES[shortcut.note]()} />
            </span>
          {/if}
        </dd>
      </div>
    {/each}
  </dl>
</Dialog>
