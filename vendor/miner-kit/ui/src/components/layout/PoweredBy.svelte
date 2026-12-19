<script lang="ts">
  import { PictureExemption } from "../ui/picture.constants";
  import { onMount } from "svelte";

  import { cn } from "$lib/utils";
  import ExternalAnchor from "../ui/ExternalAnchor.svelte";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { PARTNERS, ROTATION_FADE_MS, ROTATION_MS } from "../../lib/partners.constants";
  import { REPO_URL } from "../../platform/platform.constants";
  import { ActivityPace, startActivityTimer } from "../../lib/state/activity.svelte";
  import Icon from "../ui/Icon.svelte";
  import LinkText from "../ui/LinkText.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { LinkMark, LinkSize } from "../ui/link.constants";

  type EntryType = { url: string; label: string; name: string; mark?: string; brand?: string };

  let index = $state(0);
  let fading = $state(false);
  let hovered = false;
  let focused = false;

  const entries = $derived<EntryType[]>([
    ...PARTNERS.map((partner) => ({
      url: partner.url,
      label: t.nav_powered_by(),
      name: partner.name,
      mark: partner.mark,
      brand: partner.product,
    })),
    { url: REPO_URL, label: t.nav_support_project(), name: t.nav_star_github() },
  ]);

  const entry = $derived(entries[index % entries.length]);

  onMount(() => {
    let fade: ReturnType<typeof setTimeout> | null = null;

    const stop = startActivityTimer(
      ROTATION_MS,
      () => {
        if (hovered || focused) {
          return;
        }

        fading = true;
        fade = setTimeout(() => {
          // ! A pointer or a focus arriving during the fade keeps the entry: it never changes under them.
          if (!hovered && !focused) {
            index = (index + 1) % entries.length;
          }

          fading = false;
        }, ROTATION_FADE_MS);
      },
      ActivityPace.MOTION,
    );

    return () => {
      stop();

      if (fade) {
        clearTimeout(fade);
      }
    };
  });
</script>

<!-- ! A row that is one of our brands carries its name for the brand guard, as `BrandLink` does. -->
<span class="contents" data-brand={entry.brand}>
  <ExternalAnchor
    url={entry.url}
    class={cn(
      "group/link flex items-center gap-2.5 rounded-md p-1.5 transition-opacity duration-300 hover:bg-sidebar-accent",
      fading && "opacity-0",
    )}
    onpointerenter={() => (hovered = true)}
    onpointerleave={() => (hovered = false)}
    onfocus={() => (focused = true)}
    onblur={() => (focused = false)}
  >
    {#if entry.mark}
      <img
        data-picture-exempt={PictureExemption.LOGO}
        class="size-7 shrink-0 rounded-md"
        src={entry.mark}
        alt=""
      />
    {:else}
      <span class="flex size-7 shrink-0 items-center justify-center text-foreground">
        <Icon name={IconName.GITHUB} size={24} />
      </span>
    {/if}
    <span class="flex min-w-0 flex-col leading-tight">
      <span class="text-tiny font-bold tracking-wider text-muted-foreground uppercase">
        {entry.label}
      </span>
      <!-- ! The sidebar is narrow and some languages name the GitHub star long: the name wraps rather than being cut. -->
      <span class="min-w-0 text-hint">
        <LinkText text={entry.name} mark={LinkMark.END} size={LinkSize.MD} fit={false} />
      </span>
    </span>
  </ExternalAnchor>
</span>
