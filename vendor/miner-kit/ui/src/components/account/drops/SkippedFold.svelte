<script lang="ts">
  import { cn } from "$lib/utils";
  import type { QueueFoldType } from "../../../lib/accounts/farm-order.utils";
  import { setSkippedOpen } from "../../../lib/accounts/skipped-shown.svelte";
  import { BadgeMeaning } from "../../../lib/badge-meanings.constants";
  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import { number } from "../../../lib/format.utils";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { IconName } from "../../../lib/icons.constants";
  import { strong } from "../../../lib/text.utils";
  import Badge from "../../ui/Badge.svelte";
  import Icon from "../../ui/Icon.svelte";
  import { ROW_HOVER_CLASSES, ROW_SURFACE_CLASSES } from "../../ui/ui.constants";

  // ! The line of the queue that counts the campaigns skipped at its place and opens them.
  type SkippedFoldPropsType = {
    account: AccountSnapshotType;
    fold: QueueFoldType;
    // ! The width of what stands before a campaign's picture in the list, the arrow's here.
    leadClass: string;
  };

  let { account, fold, leadClass }: SkippedFoldPropsType = $props();
</script>

<button
  class={cn(
    "flex w-full cursor-pointer items-center gap-3 px-3 py-2.5 text-left text-hint text-muted-foreground transition-colors outline-hidden hover:text-foreground focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring focus-visible:outline-solid max-sm:gap-2",
    ROW_SURFACE_CLASSES,
    ROW_HOVER_CLASSES,
  )}
  type="button"
  aria-expanded={fold.open}
  data-skipped={fold.entries.length}
  onclick={() => setSkippedOpen(account, fold.entries, !fold.open)}
>
  <span class={cn("flex shrink-0 justify-center", leadClass)}>
    <Icon
      name={IconName.RIGHT}
      size={16}
      class={cn("transition-transform", fold.open && "rotate-90")}
    />
  </span>
  <span class="flex min-w-0 items-center gap-2">
    {t.queue_skipped()}
    <Badge text={strong(number(fold.entries.length))} meaning={BadgeMeaning.COUNT} />
  </span>
</button>
