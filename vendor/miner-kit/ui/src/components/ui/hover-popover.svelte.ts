// ! A bubble on hover or press. Only a mouse hovers: a touch's emulated hover would open the bubble
// its own tap then toggles shut. A press pins the bubble open (the hover may already show it, the
// press never closes that one), a press on a pinned bubble closes it. The press is the click
// itself, seen before the popover's own handler (`press` on `onclickcapture`): a touch's click
// comes after its pointerup by a task, so a flag that pointerup clears would miss it.
export class HoverPopover {
  open = $state(false);

  #pinned = false;
  #pressed = false;
  #leave: ReturnType<typeof setTimeout> | undefined;

  // ! Long enough to move the pointer from the trigger onto its bubble.
  static readonly LEAVE_MS = 150;

  hover = (event: PointerEvent, inside: boolean): void => {
    if (event.pointerType !== "mouse") {
      return;
    }

    clearTimeout(this.#leave);

    if (inside) {
      this.open = true;
    } else if (!this.#pinned) {
      this.#leave = setTimeout(() => (this.open = false), HoverPopover.LEAVE_MS);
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
      this.open = this.#pinned;

      return;
    }

    this.#pinned = next && this.#pinned;
    this.open = next;
  };
}
