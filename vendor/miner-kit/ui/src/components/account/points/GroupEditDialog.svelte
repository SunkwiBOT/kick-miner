<script lang="ts">
  import { untrack } from "svelte";

  import { GROUP_CHIPS_MAX, type StreamerOption } from "../../../lib/accounts/accounts.constants";
  import { differingOptions, mixedOptions, withParts } from "../../../lib/accounts/options.utils";
  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import type { ChannelType } from "../../../lib/bindings/ChannelType";
  import type { StreamerSettingsType } from "../../../lib/bindings/StreamerSettingsType";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { isLive } from "../../../lib/channels/channels.svelte";
  import ChannelLink from "../../ui/ChannelLink.svelte";
  import { AvatarSize } from "../../ui/picture.constants";
  import Dialog from "../../ui/Dialog.svelte";
  import OverflowNames from "../../ui/OverflowNames.svelte";
  import RichText from "../../ui/RichText.svelte";
  import TextButton from "../../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../../ui/button.constants";
  import { IconName } from "../../../lib/icons.constants";
  import { strong } from "../../../lib/text.utils";
  import StreamerOptions from "../StreamerOptions.svelte";

  type GroupEditDialogPropsType = {
    open: boolean;
    account: AccountSnapshotType;
    logins: string[];
    channelOf: (login: string) => ChannelType | undefined;
    onsave: (values: StreamerSettingsType, changes: StreamerOption[]) => void;
    onclose: () => void;
  };

  let { open, account, logins, channelOf, onsave, onclose }: GroupEditDialogPropsType = $props();

  let members = $state<string[]>([]);
  let draft = $state<StreamerSettingsType | null>(null);
  let mixed = $state<StreamerOption[]>([]);
  let touched = $state<StreamerOption[]>([]);

  const group = $derived(
    account.settings.channel_points.streamers.filter((s) => members.includes(s.login)),
  );

  $effect(() => {
    if (!open) {
      return;
    }

    untrack(() => {
      members = [...logins];

      const streamers = $state.snapshot(group);

      draft = streamers[0] ?? null;
      mixed = mixedOptions(streamers);
      touched = [];
    });
  });

  const shownMixed = $derived(mixed.filter((option) => !touched.includes(option)));

  const touch = (option: StreamerOption): void => {
    touched = [...new Set([...touched, ...withParts(option)])];
  };

  const changes = $derived.by((): StreamerOption[] => {
    const values = draft;

    if (!values) {
      return [];
    }

    return touched.filter((option) =>
      group.some((streamer) => differingOptions(values, streamer, [option]).length > 0),
    );
  });

  const save = (): void => {
    if (draft) {
      onsave($state.snapshot(draft), changes);
    }
  };
</script>

<Dialog
  {open}
  title={t.channel_points_group_title()}
  wide={true}
  dismissible={true}
  dirty={changes.length > 0}
  busy={false}
  closeLabel={t.common_close()}
  {onclose}
>
  <div class="flex flex-col gap-4">
    <div class="flex flex-col gap-2">
      <OverflowNames
        items={group}
        shown={GROUP_CHIPS_MAX}
        title={t.account_points_streamers()}
        key={(streamer) => streamer.login}
        words={(streamer) => [streamer.login, channelOf(streamer.login)?.display_name ?? ""]}
        class="gap-x-4 gap-y-2 text-hint"
        itemClass="min-w-0"
      >
        {#snippet item(streamer)}
          {@const channel = channelOf(streamer.login)}
          <ChannelLink
            login={streamer.login}
            name={channel?.display_name ?? streamer.login}
            avatar={channel?.avatar_url}
            size={AvatarSize.SM}
            live={isLive(streamer.login)}
          />
        {/snippet}
      </OverflowNames>
      <p class="text-hint text-muted-foreground">
        <RichText
          text={t.channel_points_group_hint({ mixed: strong(t.streamer_option_mixed()) })}
        />
      </p>
    </div>

    {#if draft}
      <StreamerOptions bind:options={draft} mixed={shownMixed} onchange={touch} />
    {/if}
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
      disabled={changes.length === 0}
      onclick={save}
    />
  {/snippet}
</Dialog>
