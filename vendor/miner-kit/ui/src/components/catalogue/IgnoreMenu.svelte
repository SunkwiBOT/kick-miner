<script lang="ts">
  import type { Snippet } from "svelte";

  import { Command, CommandItem, CommandList } from "$lib/components/ui/command";
  import { Popover, PopoverContent, PopoverTrigger } from "$lib/components/ui/popover";
  import type { CategoryEntryType } from "../../lib/bindings/CategoryEntryType";
  import { textCategory } from "../../lib/catalogue/categories.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { overlay } from "../../lib/state/overlay.svelte";
  import { categoryMarker, escapeEmphasis } from "../../lib/text.utils";
  import Icon from "../ui/Icon.svelte";
  import RichText from "../ui/RichText.svelte";
  import Tip from "../ui/Tip.svelte";
  import {
    MENU_DESCRIBED_WIDTH_CLASSES,
    MENU_EDGE_GAP,
    MENU_ITEM_CLASSES,
    MenuAlign,
  } from "../ui/menu.constants";

  type IgnoreMenuPropsType = {
    game: CategoryEntryType;
    excluded: boolean;
    align: MenuAlign;
    tooltip?: string;
    trigger: Snippet<[Record<string, unknown>, boolean]>;
    onignore: () => void;
    onexclude: () => void;
  };

  let { game, excluded, align, tooltip, trigger, onignore, onexclude }: IgnoreMenuPropsType =
    $props();

  let open = $state(false);

  // ! The game is named with its picture, in bold, as everywhere a sentence names one.
  const categories = $derived([textCategory(game)]);

  const choose = (action: () => void): void => {
    open = false;
    action();
  };
</script>

{#snippet opener(tip: Record<string, unknown>)}
  <PopoverTrigger {...tip}>
    {#snippet child({ props })}{@render trigger(props, open)}{/snippet}
  </PopoverTrigger>
{/snippet}

<!-- ! Ignoring only the campaign lets the game's next campaign be mined: the game can be excluded instead. -->
<Popover bind:open>
  {#if tooltip}
    <Tip text={escapeEmphasis(tooltip)} suppressed={open}>
      {#snippet children(tip)}{@render opener(tip)}{/snippet}
    </Tip>
  {:else}
    {@render opener({})}
  {/if}
  <PopoverContent
    class={MENU_DESCRIBED_WIDTH_CLASSES}
    align={align === MenuAlign.RIGHT ? "end" : "start"}
    collisionPadding={{
      top: MENU_EDGE_GAP,
      right: MENU_EDGE_GAP,
      left: MENU_EDGE_GAP,
      bottom: overlay.bottom + MENU_EDGE_GAP,
    }}
  >
    <Command label={t.campaign_ignore()}>
      <CommandList class="p-1" aria-label={t.campaign_ignore()}>
        <CommandItem value="campaign" class={MENU_ITEM_CLASSES} onSelect={() => choose(onignore)}>
          <Icon name={IconName.EYE_OFF} size={16} />
          <span class="flex min-w-0 flex-1 flex-col gap-0.5">
            <span>{t.queue_ignore()}</span>
            <span class="text-xs leading-snug font-normal text-muted-foreground">
              <RichText
                text={t.campaign_ignore_campaign_hint({ game: categoryMarker(0) })}
                {categories}
              />
            </span>
          </span>
        </CommandItem>
        <CommandItem
          value="game"
          class={MENU_ITEM_CLASSES}
          disabled={excluded}
          onSelect={() => choose(onexclude)}
        >
          <Icon name={IconName.OCTAGON_X} size={16} />
          <span class="flex min-w-0 flex-1 flex-col gap-0.5">
            <span>{t.campaign_exclude_game()}</span>
            <span class="text-xs leading-snug font-normal text-muted-foreground">
              <RichText
                text={excluded
                  ? t.campaign_exclude_game_already({ game: categoryMarker(0) })
                  : t.campaign_exclude_game_hint({ game: categoryMarker(0) })}
                {categories}
              />
            </span>
          </span>
        </CommandItem>
      </CommandList>
    </Command>
  </PopoverContent>
</Popover>
