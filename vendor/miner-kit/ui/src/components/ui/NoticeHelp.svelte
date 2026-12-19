<script lang="ts">
  import type { Snippet } from "svelte";

  import { buttonVariants } from "$lib/components/ui/button";
  import { Popover, PopoverContent, PopoverTrigger } from "$lib/components/ui/popover";
  import { cn } from "$lib/utils";
  import { IconName } from "../../lib/icons.constants";
  import { overlay } from "../../lib/state/overlay.svelte";
  import { escapeEmphasis } from "../../lib/text.utils";
  import Icon from "./Icon.svelte";
  import Tip from "./Tip.svelte";
  import { ICON_BUTTON_ICON_SIZES, ButtonSize } from "./button.constants";
  import { edgeFade, overscrollWhenScrollable } from "./edge-fade.utils";
  import { MENU_EDGE_GAP } from "./menu.constants";
  import { NOTICE_TONE_CLASSES, type NoticeTone } from "./ui.constants";

  // ! What a closed notice leaves where it stood, or in its module's header: a « ? » in the
  // notice's own tint whose popover shows that same notice, its buttons included. `label` names
  // the notice (its title).
  type NoticeHelpPropsType = { tone: NoticeTone; label: string; content: Snippet };

  let { tone, label, content }: NoticeHelpPropsType = $props();

  let open = $state(false);

  // ! One of the notice's own buttons or links done, its popover has served.
  const acted = (event: MouseEvent): void => {
    if (event.target instanceof Element && event.target.closest("button, a")) {
      open = false;
    }
  };
</script>

{#snippet trigger(tip: Record<string, unknown>)}
  <PopoverTrigger {...tip}>
    {#snippet child({ props })}
      <button
        {...props}
        type="button"
        aria-label={label}
        aria-expanded={open}
        class={cn(
          buttonVariants({ variant: "ghost", size: "icon-sm" }),
          NOTICE_TONE_CLASSES[tone],
          "border",
        )}
        data-notice-help
      >
        <Icon name={IconName.HELP} size={ICON_BUTTON_ICON_SIZES[ButtonSize.SM]} />
      </button>
    {/snippet}
  </PopoverTrigger>
{/snippet}

<Popover bind:open>
  <Tip text={escapeEmphasis(label)} suppressed={open}>
    {#snippet children(tip)}{@render trigger(tip)}{/snippet}
  </Tip>
  <PopoverContent
    class="max-h-(--bits-popover-content-available-height) w-[34rem] max-w-[calc(100vw-2rem)] gap-0 overflow-hidden p-0"
    align="start"
    collisionPadding={{
      top: MENU_EDGE_GAP,
      right: MENU_EDGE_GAP,
      left: MENU_EDGE_GAP,
      bottom: overlay.bottom + MENU_EDGE_GAP,
    }}
    data-notice-popover
  >
    <!-- ! Taller than a phone's room above or below its « ? »: it scrolls inside the screen. -->
    <div
      class="min-h-0 overflow-y-auto"
      onclick={acted}
      role="presentation"
      {@attach edgeFade}
      {@attach overscrollWhenScrollable}
    >
      {@render content()}
    </div>
  </PopoverContent>
</Popover>
