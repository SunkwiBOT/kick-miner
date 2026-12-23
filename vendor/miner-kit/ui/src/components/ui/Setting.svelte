<script lang="ts">
  import { tick, type Snippet } from "svelte";

  import { cn } from "$lib/utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import Badge from "./Badge.svelte";
  import InfoTip from "./InfoTip.svelte";
  import RichText from "./RichText.svelte";
  import Toggle from "./Toggle.svelte";
  import { BadgeMeaning } from "../../lib/badge-meanings.constants";
  import { FOCUS_INSIDE_CLASSES } from "./field.constants";
  import { YES_NO_CHOICES } from "./ui.utils";
  import type { TextLinkType } from "../../lib/text.utils";

  type SettingPropsType = {
    title: string;
    // ! What the title and its description leave out, behind an « i » beside the title.
    info?: string;
    description?: string;
    descriptionLinks?: TextLinkType[];
    checked: boolean;
    disabled: boolean;
    onchange: (value: boolean) => void;
    lead?: Snippet;
    mark?: string;
  };

  let {
    title,
    info,
    description,
    descriptionLinks = [],
    checked,
    disabled,
    onchange,
    lead,
    mark,
  }: SettingPropsType = $props();

  let toggle = $state<ReturnType<typeof Toggle> | null>(null);

  const id = $props.id();

  // ! The pressed button leaves with its group: the focus moves to the switch taking its place.
  const choose = async (value: boolean): Promise<void> => {
    onchange(value);
    await tick();
    toggle?.focus();
  };
</script>

<div
  class="flex items-center justify-between gap-6 py-3 [&+&]:border-t"
  data-setting
  class:opacity-60={disabled}
>
  <div class="flex min-w-0 flex-col gap-0.5">
    <!-- ! A switch's title is its label: a click on it turns the switch, except on one of our
         brands, a link like in any sentence (the click follows the link, never the switch). -->
    {#snippet name()}
      <svelte:element
        this={mark ? "span" : "label"}
        for={mark ? undefined : id}
        class="flex items-center gap-2 text-sm font-medium text-foreground"
        data-setting-title
      >
        {#if lead}{@render lead()}{/if}<span><RichText text={title} /></span>{#if mark}<Badge
            text={mark}
            meaning={BadgeMeaning.LABEL}
          />{/if}
      </svelte:element>
    {/snippet}
    {#if info}
      <span class="flex items-center gap-1.5">{@render name()}<InfoTip {title} text={info} /></span>
    {:else}
      {@render name()}
    {/if}
    {#if description}<span class="text-hint text-muted-foreground">
        <RichText text={description} links={descriptionLinks} />
      </span>{/if}
  </div>
  {#if mark}
    <div
      role="group"
      aria-label={t.setting_with_mark({ option: title, optionNote: mark })}
      class="flex shrink-0 overflow-hidden rounded-md border border-input"
    >
      {#each YES_NO_CHOICES as choice (choice.value)}
        <button
          type="button"
          class={cn(
            "h-8 px-3 text-sm font-medium text-muted-foreground transition-colors not-disabled:hover:bg-muted not-disabled:hover:text-foreground [&+&]:border-l [&+&]:border-input",
            FOCUS_INSIDE_CLASSES,
          )}
          {disabled}
          onclick={() => void choose(choice.value)}
        >
          {choice.label()}
        </button>
      {/each}
    </div>
  {:else}
    <Toggle bind:this={toggle} {id} {checked} {onchange} {disabled} label={title} />
  {/if}
</div>
