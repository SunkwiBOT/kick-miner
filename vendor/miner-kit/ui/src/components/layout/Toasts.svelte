<script lang="ts">
  import { untrack } from "svelte";

  import { Toaster } from "$lib/components/ui/sonner";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { overlay } from "../../lib/state/overlay.svelte";

  const TOAST_GAP = 8;
  const VISIBLE_TOASTS = 4;

  // ! Above the unsaved-changes bar while it shows: a toast never hides its « Save ».
  const offset = $derived(overlay.bottom > 0 ? { bottom: overlay.bottom + TOAST_GAP } : undefined);

  let holder = $state<HTMLElement | null>(null);

  // ! Where the stack rests once its toasts have slid in, plus a gap: what an open dialog leaves
  // free so that no toast covers its controls. Collapsed, sonner shows the front toast with the ones
  // behind peeking out by a gap each; expanded (hovered or focused), every toast whole, a gap apart.
  // A toast fading out still holds its place in the stack, pushing the others up, until it is gone;
  // where a toast already shows higher than that (one moving away), its own box counts.
  const measure = (root: HTMLElement): void => {
    const list = root.querySelector<HTMLElement>("[data-sonner-toaster]");
    const toasts = list
      ? [...list.querySelectorAll<HTMLElement>("[data-sonner-toast][data-visible=true]")]
      : [];

    if (!list || toasts.length === 0) {
      overlay.toasts = null;

      return;
    }

    const box = list.getBoundingClientRect();
    const height = (element: HTMLElement, property: string): number =>
      parseFloat(element.style.getPropertyValue(property)) || 0;
    const stack = toasts.some((toast) => toast.dataset.expanded === "true")
      ? toasts.reduce((sum, toast) => sum + height(toast, "--initial-height"), 0)
      : height(list, "--front-toast-height");
    const top = Math.min(
      box.bottom - stack - TOAST_GAP * toasts.length,
      ...toasts.map((toast) => toast.getBoundingClientRect().top - TOAST_GAP),
    );
    const band = overlay.toasts;

    if (band?.top !== top || band.left !== box.left || band.right !== box.right) {
      overlay.toasts = { top, left: box.left, right: box.right };
    }
  };

  $effect(() => {
    if (!holder) {
      return;
    }

    const root = holder;
    // ! Measured in the same task as the change, never a frame later: an open dialog takes its new place
    // before anything paints or reads the page with the toasts in theirs.
    const update = (): void => measure(root);
    const observer = new MutationObserver(update);

    // ! The boxes keep sliding after the last attribute change (the stack folding back once a toast
    // is gone): the end of each slide measures the band again.
    root.addEventListener("transitionend", update);
    observer.observe(root, {
      childList: true,
      subtree: true,
      attributes: true,
      attributeFilter: ["style", "data-visible", "data-removed", "data-expanded"],
    });
    window.addEventListener("resize", update);
    // ! The band it reads and writes is no dependency of this setup.
    untrack(update);

    return () => {
      observer.disconnect();
      root.removeEventListener("transitionend", update);
      window.removeEventListener("resize", update);
      overlay.toasts = null;
    };
  });
</script>

<div bind:this={holder} class="contents">
  <Toaster
    position="bottom-right"
    visibleToasts={VISIBLE_TOASTS}
    gap={TOAST_GAP}
    {offset}
    mobileOffset={offset}
    containerAriaLabel={t.toasts_region()}
  />
</div>
