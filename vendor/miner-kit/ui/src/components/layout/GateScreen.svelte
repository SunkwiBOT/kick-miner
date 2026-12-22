<script lang="ts">
  import type { Snippet } from "svelte";
  import AppLogo from "../ui/AppLogo.svelte";

  // ! Every screen shown instead of the dashboard (its password, the vault's, a server that does
  // not answer, a startup problem): one card, the app's mark, its title and sentence, then what it
  // asks. The offline page the service worker shows draws this same card (`ui/offline-page.mjs`).
  // `badge`: what stands under the title (the version a problem is about).
  type GateScreenPropsType = {
    title: string;
    text: string;
    badge?: Snippet;
    children: Snippet;
    role?: "status";
    [data: `data-${string}`]: boolean | string;
  };

  let { title, text, badge, children, role, ...data }: GateScreenPropsType = $props();
</script>

<div class="grid h-full w-full place-items-center bg-background p-6" {...data}>
  <div
    class="flex w-full max-w-110 flex-col gap-4 rounded-xl border bg-card p-7 text-center shadow-lg"
    {role}
    data-gate-card
  >
    <AppLogo class="size-16 self-center" />
    <div class="flex flex-col items-center gap-2">
      <h1 class="text-xl font-semibold">{title}</h1>
      {@render badge?.()}
    </div>
    <p class="text-hint text-muted-foreground">{text}</p>
    {@render children()}
  </div>
</div>
