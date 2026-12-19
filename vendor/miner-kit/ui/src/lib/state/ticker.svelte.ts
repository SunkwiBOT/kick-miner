import { ActivityPace, startActivityTimer } from "./activity.svelte";

const TICK_MS = 1_000;

export const ticker = $state({ now: Date.now() });

// ! A non-component global store: `$effect.root` keeps the clock alive without a component owning it.
$effect.root(() => {
  $effect(() =>
    startActivityTimer(
      TICK_MS,
      () => {
        ticker.now = Date.now();
      },
      ActivityPace.REFRESH,
    ),
  );
});
