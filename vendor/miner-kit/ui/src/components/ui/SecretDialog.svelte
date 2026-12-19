<script lang="ts">
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import Dialog from "./Dialog.svelte";
  import SecretReveal from "./SecretReveal.svelte";
  import TextButton from "./TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "./button.constants";

  // ! A secret just made (a token, a webhook's signing secret), shown this once: only its own buttons
  // close it, never a click beside it nor Escape, so a slip never loses it before it is copied.
  type SecretDialogPropsType = {
    secret: string | null;
    title: string;
    id: string;
    label: string;
    hint: string;
    onclose: () => void;
  };

  let { secret, title, id, label, hint, onclose }: SecretDialogPropsType = $props();
</script>

<Dialog
  open={secret !== null}
  {title}
  wide={false}
  dismissible={false}
  dirty={false}
  busy={false}
  closeLabel={t.common_close()}
  {onclose}
>
  <SecretReveal {id} {label} value={secret ?? ""} {hint} />
  {#snippet footer()}
    <TextButton
      label={t.common_close()}
      icon={IconName.CHECK}
      variant={ButtonVariant.PRIMARY}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={false}
      onclick={onclose}
    />
  {/snippet}
</Dialog>
