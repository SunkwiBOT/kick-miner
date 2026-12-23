// ! One bubble shows at a time: a second one, opened by passing over its trigger, would cover a
// pinned first. How to close the one that shows:
let closeShown: (() => void) | null = null;

// ! A bubble on hover or press. Only a mouse hovers: a touch's emulated hover would open the bubble
// its own tap then toggles shut. A press pins the bubble open (the hover may already show it, the
// press never closes that one), a press on a pinned bubble closes it. The press is the click
// itself, seen before the popover's own handler (`press` on `onclickcapture`): a touch's click
// comes after its pointerup by a task, so a flag that pointerup clears would miss it.
export class HoverPopover {
  open = $state(false);

  #over = false;
  #pinned = false;
  #pressed = false;
  #leave: ReturnType<typeof setTimeout> | undefined;

  // ! Long enough to move the pointer from the trigger onto its bubble.
  static readonly LEAVE_MS = 150;

  #closeSoon(): void {
    if (!this.#pinned) {
      this.#leave = setTimeout(() => (this.open = false), HoverPopover.LEAVE_MS);
    }
  }

  #show(open: boolean): void {
    if (open && closeShown !== this.#close) {
      closeShown?.();
      closeShown = this.#close;
    }

    this.open = open;
  }

  readonly #close = (): void => {
    clearTimeout(this.#leave);
    this.#pinned = false;
    this.open = false;
  };

  // ! `inside` on the trigger comes from its moves, never from entering it: a trigger that comes
  // under a still pointer (a dialog opening, a list scrolling) opens nothing. Only the first move
  // of a visit counts: a bubble closed by a press or Escape stays closed under the pointer.
  hover = (event: PointerEvent, inside: boolean): void => {
    if (event.pointerType !== "mouse" || (inside && this.#over)) {
      return;
    }

    this.#over = inside;

    clearTimeout(this.#leave);

    if (inside) {
      this.#show(true);
    } else {
      this.#closeSoon();
    }
  };

  // ! The pointer on the bubble itself, which keeps it open and says nothing of the trigger.
  hold = (event: PointerEvent, inside: boolean): void => {
    if (event.pointerType !== "mouse") {
      return;
    }

    clearTimeout(this.#leave);

    if (!inside) {
      this.#closeSoon();
    }
  };

  press = (): void => {
    this.#pressed = true;
  };

  // ! The popover's own changes: a press on the trigger pins or unpins the bubble, anything else
  // (Escape, a click outside, the keyboard on the trigger) opens or closes it as it says.
  change = (next: boolean): void => {
    clearTimeout(this.#leave);

    if (this.#pressed) {
      this.#pressed = false;
      this.#pinned = !(this.open && this.#pinned);
      this.#show(this.#pinned);

      return;
    }

    this.#pinned = next && this.#pinned;
    this.#show(next);
  };
}
