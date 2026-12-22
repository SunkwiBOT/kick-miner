<script lang="ts">
  import { ImportLineStatus, maskToken } from "../../lib/accounts/token-import.utils";
  import type { TokenLineType } from "../../lib/accounts/token-import.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { BadgeMeaning } from "../../lib/badge-meanings.constants";
  import { tokenCheckNote } from "../../platform/tokens";
  import { cn } from "$lib/utils";
  import AvatarImage from "../ui/AvatarImage.svelte";
  import { PictureKind } from "../ui/picture.constants";
  import Icon from "../ui/Icon.svelte";
  import IconButton from "../ui/IconButton.svelte";
  import Spinner from "../ui/Spinner.svelte";
  import { badgeClasses } from "../ui/badge.constants";
  import { ButtonSize, ButtonVariant } from "../ui/button.constants";

  type ImportTokenLinePropsType = {
    line: TokenLineType;
    onremove: (() => void) | undefined;
  };

  let { line, onremove }: ImportTokenLinePropsType = $props();

  const STATUS_CLASSES: Record<ImportLineStatus, string> = {
    [ImportLineStatus.PENDING]: "border-dashed border-input text-muted-foreground",
    [ImportLineStatus.CHECKING]: "border-dashed border-input text-muted-foreground",
    [ImportLineStatus.VALID]: badgeClasses(BadgeMeaning.DONE),
    [ImportLineStatus.ALREADY_ADDED]: badgeClasses(BadgeMeaning.OFF),
    [ImportLineStatus.REFRESHED]: badgeClasses(BadgeMeaning.DONE),
    [ImportLineStatus.DUPLICATE]: badgeClasses(BadgeMeaning.ATTENTION),
    [ImportLineStatus.INVALID]: badgeClasses(BadgeMeaning.ERROR),
    [ImportLineStatus.OTHER_ERROR]: badgeClasses(BadgeMeaning.ERROR),
    [ImportLineStatus.NOT_IMPORTED]: badgeClasses(BadgeMeaning.OFF),
  };

  const STATUS_LABELS: Partial<Record<ImportLineStatus, () => string>> = {
    [ImportLineStatus.CHECKING]: () => t.import_tokens_status_pending(),
    [ImportLineStatus.VALID]: () => t.import_tokens_status_valid(),
    [ImportLineStatus.ALREADY_ADDED]: () => t.import_tokens_status_already_added(),
    [ImportLineStatus.REFRESHED]: () => t.import_tokens_status_refreshed(),
    [ImportLineStatus.DUPLICATE]: () => t.import_tokens_status_duplicate(),
    [ImportLineStatus.INVALID]: () => t.import_tokens_status_invalid(),
    [ImportLineStatus.NOT_IMPORTED]: () => t.import_tokens_status_not_imported(),
  };

  const label = $derived(
    line.status === ImportLineStatus.OTHER_ERROR
      ? (line.reason ?? "")
      : (STATUS_LABELS[line.status]?.() ?? ""),
  );
  const note = $derived(line.check ? tokenCheckNote(line.check) : null);
  const shown = $derived(line.check?.display_name ?? (line.token ? maskToken(line.token) : ""));
</script>

<li
  class={cn(
    "flex shrink-0 flex-col gap-1 rounded-md border px-2 py-1.5 text-hint",
    STATUS_CLASSES[line.status],
  )}
>
  <div class="flex items-center gap-2">
    {#if line.status === ImportLineStatus.CHECKING}
      <Spinner size={14} />
    {:else if line.status === ImportLineStatus.VALID || line.status === ImportLineStatus.ALREADY_ADDED || line.status === ImportLineStatus.REFRESHED}
      <Icon name={IconName.CHECK} size={14} />
    {:else if line.status === ImportLineStatus.DUPLICATE}
      <Icon name={IconName.COPY} size={14} />
    {:else if line.status === ImportLineStatus.NOT_IMPORTED}
      <Icon name={IconName.MINUS} size={14} />
    {:else}
      <Icon name={IconName.X} size={14} />
    {/if}
    {#if line.check}
      <AvatarImage
        url={line.check.avatar_url}
        name={line.check.display_name}
        kind={PictureKind.PERSON}
        class="size-5.5 text-initial-sm"
      />
    {/if}
    <span class="min-w-0 flex-1 truncate font-medium">
      {shown}
    </span>
    <span class="min-w-0 shrink truncate text-muted-foreground">{label}</span>
    {#if onremove}
      <!-- ! It takes the line out of this import, never deletes an account: « Remove <line> ». -->
      <IconButton
        icon={IconName.X}
        label={`${t.confirm_remove()} ${shown}`.trim()}
        busy={false}
        disabled={false}
        variant={ButtonVariant.DANGER_GHOST}
        size={ButtonSize.SM}
        onclick={onremove}
      />
    {/if}
  </div>
  {#if note}
    <p class="flex items-start gap-1.5 pl-[22px] text-muted-foreground">
      <Icon name={IconName.ALERT} size={12} class="mt-0.5" />
      <span class="min-w-0">{note}</span>
    </p>
  {/if}
</li>
