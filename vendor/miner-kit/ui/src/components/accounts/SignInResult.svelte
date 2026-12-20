<script lang="ts">
  import type { Snippet } from "svelte";

  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { accountPerson, personMarker } from "../../lib/text.utils";
  import Icon from "../ui/Icon.svelte";
  import RichText from "../ui/RichText.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";

  type SignInResultPropsType = {
    account: AccountSnapshotType;
    refreshed: boolean;
    actions: Snippet | undefined;
    onclose: () => void;
    onconfigure: (() => void) | undefined;
  };

  let {
    account,
    refreshed,
    actions = $bindable(),
    onclose,
    onconfigure,
  }: SignInResultPropsType = $props();

  $effect.pre(() => {
    actions = footer;
  });
</script>

<div
  class="flex flex-col items-center gap-3 py-6 text-center"
  role="status"
  data-sign-in-result={refreshed ? "refreshed" : "added"}
>
  <span
    class="inline-flex size-10 items-center justify-center rounded-full border border-success-emphasis/30 bg-success text-success-foreground"
  >
    <Icon name={IconName.CHECK} size={20} />
  </span>
  {#if refreshed}
    <p class="text-base font-semibold">
      <RichText
        text={t.login_refreshed({ account: personMarker(0) })}
        people={[accountPerson(account)]}
      />
    </p>
  {:else}
    <strong class="text-base">{t.login_succeeded()}</strong>
    <p><RichText text={personMarker(0)} people={[accountPerson(account)]} /></p>
  {/if}
</div>

{#snippet footer()}
  {#if onconfigure}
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
      label={t.import_tokens_configure({ count: 1 })}
      icon={IconName.SETTINGS}
      variant={ButtonVariant.PRIMARY}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={false}
      onclick={onconfigure}
    />
  {:else}
    <TextButton
      label={t.common_close()}
      icon={IconName.X}
      variant={ButtonVariant.PRIMARY}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={false}
      onclick={onclose}
    />
  {/if}
{/snippet}
