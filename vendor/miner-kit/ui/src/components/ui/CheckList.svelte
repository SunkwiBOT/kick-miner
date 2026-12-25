<script lang="ts" module>
  export type CheckItemType = {
    value: string;
    label: string;
    image: string | undefined;
    hint: string;
    channel: { live: boolean } | null;
    disabled?: boolean;
  };
</script>

<script lang="ts">
  import TextButton from "./TextButton.svelte";
  import { Checkbox } from "$lib/components/ui/checkbox";
  import { cn } from "$lib/utils";
  import Avatar from "./Avatar.svelte";
  import ChannelAvatar from "./ChannelAvatar.svelte";
  import EmptyState from "./EmptyState.svelte";
  import LiveText from "./LiveText.svelte";
  import RichText from "./RichText.svelte";
  import { selectedCount } from "./selection.utils";
  import { AvatarSize } from "./picture.constants";
  import { ButtonSize, ButtonType, ButtonVariant } from "./button.constants";
  import { IconName } from "../../lib/icons.constants";
  import { edgeFade } from "./edge-fade.utils";
  import { ROW_HOVER_CLASSES, ROW_SURFACE_CLASSES, WINDOW_LIST_CLASSES } from "./ui.constants";

  type CheckListPropsType = {
    items: CheckItemType[];
    selected: string[];
    label: string;
    allLabel: string;
    noneLabel: string;
    empty: string;
    onchange: (selected: string[]) => void;
  };

  let { items, selected, label, allLabel, noneLabel, empty, onchange }: CheckListPropsType =
    $props();

  const chosen = $derived(new Set(selected));
  const rows = $derived(items.map((item) => ({ ...item, disabled: item.disabled ?? false })));
  const enabled = $derived(rows.filter((item) => !item.disabled));

  const toggle = (value: string, checked: boolean): void =>
    onchange(checked ? [...selected, value] : selected.filter((item) => item !== value));
</script>

{#if items.length === 0}
  <EmptyState text={empty} />
{:else}
  <div class="flex flex-col overflow-hidden rounded-lg border">
    <div class="flex flex-wrap items-center justify-between gap-2 border-b bg-muted/50 px-3 py-2">
      <LiveText
        live={selectedCount(selected.length, enabled.length)}
        class="text-hint text-muted-foreground"
      />
      <div class="flex flex-wrap gap-1.5">
        <TextButton
          label={allLabel}
          icon={IconName.CHECK}
          variant={ButtonVariant.OUTLINE}
          size={ButtonSize.SM}
          type={ButtonType.BUTTON}
          disabled={enabled.length === 0 || enabled.every((item) => chosen.has(item.value))}
          onclick={() => onchange(enabled.map((item) => item.value))}
        />
        <TextButton
          label={noneLabel}
          icon={IconName.X}
          variant={ButtonVariant.OUTLINE}
          size={ButtonSize.SM}
          type={ButtonType.BUTTON}
          disabled={selected.length === 0}
          onclick={() => onchange([])}
        />
      </div>
    </div>
    <ul
      class={cn("m-0 flex list-none flex-col overflow-y-auto p-0", WINDOW_LIST_CLASSES)}
      {@attach edgeFade}
      aria-label={label}
    >
      {#each rows as item (item.value)}
        <li class="shrink-0 border-b last:border-b-0">
          <!-- ! The checkbox already says it's selected: a checked row keeps only its hover tint,
          never a lit background too. -->
          <label
            class={cn(
              "flex items-center gap-3 px-3 py-2.5",
              ROW_SURFACE_CLASSES,
              item.disabled
                ? "cursor-not-allowed opacity-60"
                : ["cursor-pointer", ROW_HOVER_CLASSES],
            )}
          >
            <Checkbox
              checked={chosen.has(item.value)}
              disabled={item.disabled}
              onCheckedChange={(checked) => toggle(item.value, checked === true)}
            />
            {#if item.channel}
              <ChannelAvatar
                url={item.image}
                name={item.label}
                size={AvatarSize.SM}
                live={item.channel.live}
              />
            {:else}
              <Avatar url={item.image} name={item.label} size={AvatarSize.SM} />
            {/if}
            <div class="flex min-w-0 flex-1 flex-wrap items-baseline gap-x-2 gap-y-0.5">
              <span class="font-semibold">{item.label}</span>
              {#if item.hint}<span class="text-xs text-muted-foreground">
                  <RichText text={item.hint} />
                </span>{/if}
            </div>
          </label>
        </li>
      {/each}
    </ul>
  </div>
{/if}
