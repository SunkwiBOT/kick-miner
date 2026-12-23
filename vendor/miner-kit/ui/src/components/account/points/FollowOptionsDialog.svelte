<script lang="ts">
  import { untrack } from "svelte";

  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import type { StreamerSettingsType } from "../../../lib/bindings/StreamerSettingsType";
  import { sameValue } from "../../../lib/compare.utils";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { IconName } from "../../../lib/icons.constants";
  import { asOptions, asStreamer, setFollowOptions } from "../../../lib/points/follow-sync.utils";
  import { updateAccountSettings } from "../../../lib/state/account-settings.svelte";
  import { accountChange, changedWhenSaved } from "../../../lib/state/bulk.svelte";
  import { ChangeKind } from "../../../lib/state/state.constants";
  import Dialog from "../../ui/Dialog.svelte";
  import TextButton from "../../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../../ui/button.constants";
  import FollowedOptions from "../FollowedOptions.svelte";

  // ! The options of the channels « Add the channels I follow » adds, in the form of a channel's own.
  type FollowOptionsDialogPropsType = {
    open: boolean;
    account: AccountSnapshotType;
    onclose: () => void;
  };

  let { open, account, onclose }: FollowOptionsDialogPropsType = $props();

  let draft = $state<StreamerSettingsType | null>(null);
  let opened = $state<StreamerSettingsType | null>(null);
  const dirty = $derived(!sameValue(draft, opened));

  $effect(() => {
    if (!open) {
      return;
    }

    untrack(() => {
      const options = $state.snapshot(account.settings.channel_points.follow_sync.options);

      draft = asStreamer(options);
      opened = asStreamer(structuredClone(options));
    });
  });

  const save = (): void => {
    if (draft) {
      const options = asOptions($state.snapshot(draft));
      const synced = $state.snapshot(account.follow_sync.channels);

      void changedWhenSaved(
        updateAccountSettings(account.id, (settings) =>
          setFollowOptions(settings, synced, options),
        ),
        account.id,
        accountChange(ChangeKind.SETTINGS),
        (settings, target) => setFollowOptions(settings, target.follow_sync.channels, options),
      );
    }

    onclose();
  };
</script>

<Dialog
  {open}
  title={t.follow_sync_options()}
  wide={true}
  dismissible={true}
  {dirty}
  busy={false}
  closeLabel={t.common_close()}
  {onclose}
>
  <div class="flex flex-col gap-4">
    <p class="text-hint text-muted-foreground">{t.follow_sync_options_hint()}</p>
    {#if draft}<FollowedOptions bind:options={draft} />{/if}
  </div>
  {#snippet footer()}
    <TextButton
      label={t.common_cancel()}
      icon={IconName.X}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={false}
      onclick={onclose}
    />
    <TextButton
      label={t.common_save()}
      icon={IconName.CHECK}
      variant={ButtonVariant.PRIMARY}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={!dirty}
      onclick={save}
    />
  {/snippet}
</Dialog>
