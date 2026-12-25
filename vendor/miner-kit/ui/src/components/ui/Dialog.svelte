<script lang="ts">
  import type { Snippet } from "svelte";
  import { on } from "svelte/events";
  import type { TransitionConfig } from "svelte/transition";

  import {
    Dialog as DialogRoot,
    DialogContent,
    DialogHeader,
    DialogTitle,
  } from "$lib/components/ui/dialog";
  import { cn } from "$lib/utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import Dialog from "./Dialog.svelte";
  import DialogActions from "./DialogActions.svelte";
  import IconButton from "./IconButton.svelte";
  import RichText from "./RichText.svelte";
  import TextButton from "./TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "./button.constants";
  import { IconName } from "../../lib/icons.constants";
  import { overlay } from "../../lib/state/overlay.svelte";
  import { edgeFade } from "./edge-fade.utils";

  type DialogPropsType = {
    open: boolean;
    title: string;
    wide: boolean;
    // ! How it closes: a click beside it, Escape and the cross close it, unless one of these says
    // otherwise. `dismissible` false: only its own buttons close it, never a click beside nor Escape.
    // `dirty`: unsaved changes, every close asks to discard them first. `busy`: an operation runs, a
    // click beside is ignored, Escape and the cross close it and `onclose` cancels the operation.
    dismissible: boolean;
    dirty: boolean;
    busy: boolean;
    closeLabel: string;
    onclose: () => void;
    children: Snippet;
    lead?: Snippet;
    footer?: Snippet;
    // ! Its own size, past what `wide` gives.
    class?: string;
    // ! Its content fills the body's height and scrolls its own part (a results list), the rest
    // of it staying in view.
    fill?: boolean;
  };

  let {
    open,
    title,
    wide,
    dismissible,
    dirty,
    busy,
    closeLabel,
    onclose,
    children,
    lead,
    footer,
    class: className,
    fill = false,
  }: DialogPropsType = $props();

  let discarding = $state(false);

  $effect.pre(() => {
    if (!open) {
      discarding = false;
    }
  });

  const requestClose = (): void => {
    if (dirty) {
      discarding = true;
    } else {
      onclose();
    }
  };

  const discard = (): void => {
    discarding = false;
    onclose();
  };

  let content = $state<HTMLElement | null>(null);
  let scrolled = $state(false);

  // ! No toast covers the dialog's controls: while toasts show below it, the dialog rises and shrinks
  // to end above their band, its content scrolling, and comes back down once they are gone.
  const toastRoom = $derived.by(() => {
    const band = overlay.toasts;

    if (!band || !content) {
      return 0;
    }

    const box = content.getBoundingClientRect();

    return box.left < band.right && box.right > band.left
      ? Math.max(0, window.innerHeight - band.top)
      : 0;
  });

  // ! Centred as usual, unless its bottom would reach the band: then just above it.
  const toastStyle = $derived(
    toastRoom > 0
      ? `translate: -50% min(-50%, calc(50dvh - ${toastRoom}px - 100%)); max-height: min(90dvh, calc(100dvh - ${toastRoom}px - 1rem));`
      : undefined,
  );

  // ! Mounted only while open or closing: its portal then lands last, so a sheet opened over another one stacks on top.
  let mounted = $state(false);

  $effect.pre(() => {
    if (open) {
      mounted = true;
    }
  });

  // ! What closes a dialog often empties it too (the campaign it shows becomes none): a branch
  // leaving with a transition stops updating, so it keeps what it showed until the dialog itself,
  // faded out, is unmounted. Only longer than that fade.
  const held = (_element: Element): TransitionConfig => ({ duration: 1000 });

  let body = $state<HTMLElement | null>(null);

  // ! The close cross is never focused first: it would show selected, its tip open. Nor is a field
  // further down than what shows: the window opens at its top.
  const focusFirst = (event: Event): void => {
    event.preventDefault();
    scrolled = false;

    const field = content?.querySelector<HTMLElement>(
      "input:not([type=hidden]):not([disabled]), textarea:not([disabled])",
    );

    const inView =
      field && body && field.getBoundingClientRect().bottom <= body.getBoundingClientRect().bottom;

    (inView ? field : content)?.focus({ preventScroll: true });
  };

  const inToaster = (target: EventTarget | null): boolean =>
    target instanceof Element && target.closest("[data-sonner-toaster]") !== null;

  // ! Every close goes through `requestClose`: bits-ui's own one is always stopped. A toast's action
  // follows up on this sheet ("Apply to other accounts"): using it keeps the sheet open.
  const outside = (event: PointerEvent): void => {
    event.preventDefault();

    if (dismissible && !busy && !inToaster(event.target)) {
      requestClose();
    }
  };

  const escape = (event: KeyboardEvent): void => {
    event.preventDefault();

    if (dismissible) {
      requestClose();
    }
  };

  // ! The sheet's focus trap pulls back any focus that leaves it, from a document capture listener: stopped
  // earlier, at the window, for a toast reached by keyboard (Alt+T, sonner's own shortcut).
  $effect(() => {
    if (!open) {
      return;
    }

    return on(
      window,
      "focusin",
      (event) => {
        if (inToaster(event.target)) {
          event.stopImmediatePropagation();
        }
      },
      { capture: true },
    );
  });
</script>

{#if mounted}
  <DialogRoot
    {open}
    onOpenChangeComplete={(next) => {
      // ! A reopen can land before the previous close's own completion fires: that stale event would
      // otherwise unmount the dialog that is open again, and swallow the next Escape.
      if (next === open) {
        mounted = next;
      }
    }}
  >
    <DialogContent
      bind:ref={content}
      tabindex={-1}
      onOpenAutoFocus={focusFirst}
      showCloseButton={false}
      onInteractOutside={outside}
      onEscapeKeydown={escape}
      style={toastStyle}
      class={cn(
        // ! It clears the toasts in one step, never sliding: a toast takes its new place at once (the taller
        // one behind the front toast gone), so a dialog still sliding up would leave its controls under it.
        "flex max-h-[90dvh] flex-col gap-0 p-0 outline-none transition-none",
        wide ? "sm:max-w-3xl" : "sm:max-w-lg",
        className,
      )}
    >
      {#if open}
        <div class="contents" out:held>
          <DialogHeader
            class={cn("border-b px-5 pt-5 pb-3", scrolled ? "border-border" : "border-transparent")}
          >
            <DialogTitle class="flex items-center gap-2.5 pr-8 text-base font-semibold">
              {#if lead}{@render lead()}{/if}
              <span class="line-clamp-2 min-w-0 break-words">
                <RichText text={title} plain={true} />
              </span>
            </DialogTitle>
          </DialogHeader>
          <div class="absolute top-[18px] right-4">
            <IconButton
              icon={IconName.X}
              label={closeLabel}
              busy={false}
              disabled={false}
              variant={ButtonVariant.GHOST}
              size={ButtonSize.SM}
              onclick={requestClose}
            />
          </div>
          <div
            class={cn(
              // ! One column no wider than the dialog: a long unbroken line would widen the track past the edge.
              // ! A reserved gutter: content below (a reward grid's columns) never shifts between a sheet
              // that needs to scroll and one that does not.
              // ! `relative`: a text for screen readers alone stays in the part that scrolls, never past
              // the window's edge.
              "relative grid min-h-0 grid-cols-[minmax(0,1fr)] gap-4 overflow-y-auto px-5 pt-1 [scrollbar-gutter:stable]",
              footer ? "pb-4" : "pb-5",
              fill && "grid-rows-[minmax(0,1fr)]",
            )}
            bind:this={body}
            onscroll={(event) => (scrolled = event.currentTarget.scrollTop > 0)}
            {@attach edgeFade}
          >
            {@render children()}
          </div>
          {#if footer}
            <DialogActions>{@render footer()}</DialogActions>
          {/if}
        </div>
      {/if}
    </DialogContent>
  </DialogRoot>
  <Dialog
    open={discarding}
    title={t.discard_title()}
    wide={false}
    dismissible={true}
    dirty={false}
    busy={false}
    closeLabel={t.common_close()}
    onclose={() => (discarding = false)}
  >
    <p class="text-hint text-muted-foreground">{t.common_unsaved_lost()}</p>
    {#snippet footer()}
      <TextButton
        label={t.discard_keep()}
        icon={IconName.EDIT}
        variant={ButtonVariant.OUTLINE}
        size={ButtonSize.MD}
        type={ButtonType.BUTTON}
        disabled={false}
        onclick={() => (discarding = false)}
      />
      <TextButton
        label={t.discard_confirm()}
        icon={IconName.TRASH}
        variant={ButtonVariant.DANGER}
        size={ButtonSize.MD}
        type={ButtonType.BUTTON}
        disabled={false}
        onclick={discard}
      />
    {/snippet}
  </Dialog>
{/if}
