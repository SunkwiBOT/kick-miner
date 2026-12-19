<script lang="ts">
  import type { Snippet } from "svelte";

  import TextButton from "./TextButton.svelte";
  import { t } from "../../lib/i18n/i18n.svelte";
  import type { TextCategoryType, TextPersonType } from "../../lib/text.utils";
  import ActionButton from "./ActionButton.svelte";
  import Dialog from "./Dialog.svelte";
  import RichText from "./RichText.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "./button.constants";
  import { IconName } from "../../lib/icons.constants";

  type ConfirmDialogPropsType = {
    open: boolean;
    title: string;
    text: string;
    people?: TextPersonType[];
    categories?: TextCategoryType[];
    confirmLabel: string;
    busyLabel: string;
    confirmIcon: IconName;
    confirmVariant: ButtonVariant;
    busy: boolean;
    lead?: Snippet;
    extra?: Snippet;
    onconfirm: () => unknown;
    oncancel: () => void;
  };

  let {
    open,
    title,
    text,
    people,
    categories,
    confirmLabel,
    busyLabel,
    confirmIcon,
    confirmVariant,
    busy,
    lead,
    extra,
    onconfirm,
    oncancel,
  }: ConfirmDialogPropsType = $props();
</script>

<Dialog
  {open}
  {title}
  wide={false}
  dismissible={true}
  dirty={false}
  {busy}
  closeLabel={t.common_close()}
  onclose={oncancel}
  {lead}
>
  <p class="text-hint text-muted-foreground"><RichText {text} {people} {categories} /></p>
  {#if extra}{@render extra()}{/if}
  {#snippet footer()}
    <TextButton
      label={t.common_cancel()}
      icon={IconName.X}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={busy}
      onclick={oncancel}
    />
    <ActionButton
      icon={confirmIcon}
      label={confirmLabel}
      {busyLabel}
      {busy}
      disabled={false}
      variant={confirmVariant}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      onclick={onconfirm}
    />
  {/snippet}
</Dialog>
