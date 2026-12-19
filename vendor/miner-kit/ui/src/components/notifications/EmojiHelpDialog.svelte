<script lang="ts">
  import { t } from "../../lib/i18n/i18n.svelte";
  import { code, escapeEmphasis } from "../../lib/text.utils";
  import Dialog from "../ui/Dialog.svelte";
  import Icon from "../ui/Icon.svelte";
  import RichText from "../ui/RichText.svelte";
  import Tip from "../ui/Tip.svelte";
  import {
    EMOJI_KEY_CLASSES,
    EMOJI_SHORTCUTS,
    EmojiShortcutNote,
    SPACE_KEY,
  } from "./notifications.constants";

  type EmojiHelpDialogPropsType = { open: boolean; onclose: () => void };

  let { open, onclose }: EmojiHelpDialogPropsType = $props();

  const keyName = (key: string): string => (key === SPACE_KEY ? t.notify_key_space() : key);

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
              <span class="inline-flex items-center gap-1">
                {#each combination as key, at (at)}
                  {#if at > 0}<span aria-hidden="true" class="text-muted-foreground">+</span>{/if}
                  {#if key.icon}
                    {@const icon = key.icon}
                    <Tip text={escapeEmphasis(key.name)}>
                      {#snippet children(props)}
                        <kbd {...props} class={EMOJI_KEY_CLASSES}>
                          <Icon name={icon} size={12} class="my-0.5" />
                          <span class="sr-only">{key.name}</span>
                        </kbd>
                      {/snippet}
                    </Tip>
                  {:else}
                    <kbd class={EMOJI_KEY_CLASSES}>{keyName(key.name)}</kbd>
                  {/if}
                {/each}
              </span>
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
