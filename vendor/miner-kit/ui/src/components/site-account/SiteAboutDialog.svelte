<script lang="ts">
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import Dialog from "../ui/Dialog.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import SiteAbout from "./SiteAbout.svelte";

  // ! What signing in is for, read before choosing to: `signInLabel` is the banner's own button.
  type SiteAboutDialogPropsType = {
    open: boolean;
    signInLabel: string;
    onsignin: () => void;
    onclose: () => void;
  };

  let { open, signInLabel, onsignin, onclose }: SiteAboutDialogPropsType = $props();
</script>

<Dialog
  {open}
  title={t.account_about_title()}
  wide={false}
  dismissible={true}
  dirty={false}
  busy={false}
  closeLabel={t.common_close()}
  {onclose}
>
  <SiteAbout />
  {#snippet footer()}
    <TextButton
      label={t.common_close()}
      icon={IconName.X}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={false}
      onclick={onclose}
    />
    <TextButton
      label={signInLabel}
      icon={IconName.LOG_IN}
      variant={ButtonVariant.PRIMARY}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={false}
      onclick={() => {
        onclose();
        onsignin();
      }}
    />
  {/snippet}
</Dialog>
