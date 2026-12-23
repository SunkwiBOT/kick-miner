<script lang="ts">
  import { untrack } from "svelte";

  import { Input } from "$lib/components/ui/input";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import { CommandName } from "../../lib/bindings/CommandName";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { run } from "../../lib/state/session";
  import { coreLimits } from "../../lib/state/limits";
  import { ToastKind } from "../../lib/state/state.constants";
  import { toast } from "../../lib/state/toasts";
  import { personMarker, strong } from "../../lib/text.utils";
  import ActionButton from "./ActionButton.svelte";
  import Dialog from "./Dialog.svelte";
  import FormField from "./FormField.svelte";
  import RichText from "./RichText.svelte";
  import TextButton from "./TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "./button.constants";

  type NicknameDialogPropsType = {
    open: boolean;
    account: AccountSnapshotType;
    onclose: () => void;
  };

  let { open, account, onclose }: NicknameDialogPropsType = $props();

  const uid = $props.id();
  const max = $derived(coreLimits().nickname_max_length);
  const saved = $derived(account.nickname ?? "");
  const real = $derived({ name: account.display_name, avatar: account.avatar_url, channel: null });

  let value = $state("");
  let saving = $state(false);

  $effect.pre(() => {
    if (open) {
      untrack(() => (value = saved));
    }
  });

  const save = async (typed: string): Promise<void> => {
    const text = typed.trim();
    const nickname = text === account.display_name ? "" : text;

    if (nickname === saved) {
      onclose();

      return;
    }

    saving = true;

    const done = await run({
      command: CommandName.SET_ACCOUNT_NICKNAME,
      account_id: account.id,
      nickname: nickname || null,
    });

    saving = false;

    if (!done) {
      return;
    }

    onclose();
    toast(ToastKind.SUCCESS, nickname ? t.nickname_saved() : t.nickname_removed(), {
      description: nickname
        ? t.nickname_saved_detail({ account: personMarker(0), nickname: personMarker(1) })
        : t.nickname_removed_detail({ account: personMarker(0) }),
      people: [real, { ...real, name: nickname }],
    });
  };
</script>

<Dialog
  {open}
  title={t.nickname_title()}
  wide={false}
  dismissible={true}
  dirty={value.trim() !== saved}
  busy={saving}
  closeLabel={t.common_close()}
  {onclose}
>
  <form
    id="{uid}-form"
    class="flex flex-col gap-4"
    onsubmit={(event) => {
      event.preventDefault();
      void save(value);
    }}
  >
    <p class="text-hint text-muted-foreground">
      <RichText text={t.nickname_text({ account: personMarker(0) })} people={[real]} />
    </p>
    <FormField
      id="{uid}-nickname"
      label={t.nickname()}
      hint={t.nickname_hint({ max: strong(max) })}
    >
      <Input
        id="{uid}-nickname"
        maxlength={max}
        placeholder={account.display_name}
        autocomplete="off"
        disabled={saving}
        bind:value
      />
    </FormField>
    <p class="text-hint text-muted-foreground"><RichText text={t.nickname_both()} /></p>
  </form>
  {#snippet footer()}
    {#if saved}
      <span class="sm:mr-auto">
        <TextButton
          label={t.nickname_reset()}
          icon={IconName.UNDO}
          variant={ButtonVariant.GHOST}
          size={ButtonSize.MD}
          type={ButtonType.BUTTON}
          disabled={saving}
          onclick={() => save("")}
        />
      </span>
    {/if}
    <TextButton
      label={t.common_cancel()}
      icon={IconName.X}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={saving}
      onclick={onclose}
    />
    <ActionButton
      icon={IconName.CHECK}
      label={t.common_save()}
      busyLabel={t.common_saving()}
      busy={saving}
      disabled={value.trim() === saved}
      variant={ButtonVariant.PRIMARY}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      onclick={() => save(value)}
    />
  {/snippet}
</Dialog>
