<script lang="ts">
  import { t } from "../../lib/i18n/i18n.svelte";
  import { escapeEmphasis } from "../../lib/text.utils";
  import Icon from "./Icon.svelte";
  import Tip from "./Tip.svelte";
  import { KEY_CAP_CLASSES, SPACE_KEY, type ShortcutKeyType } from "./keys.constants";

  // ! Keys pressed together, each on its own cap.
  type KeyComboPropsType = { keys: ShortcutKeyType[] };

  let { keys }: KeyComboPropsType = $props();

  const keyName = (key: string): string => (key === SPACE_KEY ? t.notify_key_space() : key);
</script>

<span class="inline-flex items-center gap-1">
  {#each keys as key, at (at)}
    {#if at > 0}<span aria-hidden="true" class="text-muted-foreground">+</span>{/if}
    {#if key.icon}
      {@const icon = key.icon}
      <Tip text={escapeEmphasis(key.name)}>
        {#snippet children(props)}
          <kbd {...props} class={KEY_CAP_CLASSES}>
            <Icon name={icon} size={12} class="my-0.5" />
            <span class="sr-only">{key.name}</span>
          </kbd>
        {/snippet}
      </Tip>
    {:else}
      <kbd class={KEY_CAP_CLASSES}>{keyName(key.name)}</kbd>
    {/if}
  {/each}
</span>
