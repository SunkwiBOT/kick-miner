<script lang="ts">
  import { t } from "../../lib/i18n/i18n.svelte";
  import Dialog from "../ui/Dialog.svelte";

  // ! A plain list, never an accordion for a single item.
  type FaqEntryType = { question: string; answer: string };

  type FaqDialogPropsType = { open: boolean; entries: FaqEntryType[]; onclose: () => void };

  let { open, entries, onclose }: FaqDialogPropsType = $props();
</script>

<Dialog
  {open}
  title={t.faq_dialog_title()}
  wide={false}
  dismissible={true}
  dirty={false}
  busy={false}
  closeLabel={t.common_close()}
  {onclose}
>
  <ol class="flex flex-col gap-4">
    {#each entries as entry (entry.question)}
      <li class="flex flex-col gap-1">
        <strong class="text-sm font-semibold">{entry.question}</strong>
        <p class="text-hint text-muted-foreground">{entry.answer}</p>
      </li>
    {/each}
  </ol>
</Dialog>
