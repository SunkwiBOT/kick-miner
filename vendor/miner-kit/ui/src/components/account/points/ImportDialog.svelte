<script lang="ts">
  import { ImportSource } from "../../../lib/accounts/accounts.constants";
  import { newStreamer } from "../../../lib/accounts/import.svelte";
  import type { AccountSettingsType } from "../../../lib/bindings/AccountSettingsType";
  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import type { ChannelType } from "../../../lib/bindings/ChannelType";
  import { rememberChannels } from "../../../lib/channels/channels.svelte";
  import { peopleMarkers } from "../../../lib/format.utils";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { changeAccounts, streamerChange, streamersCounted } from "../../../lib/state/bulk.svelte";
  import { ChangeKind } from "../../../lib/state/state.constants";
  import { accountPerson, strong } from "../../../lib/text.utils";
  import ActionButton from "../../ui/ActionButton.svelte";
  import Dialog from "../../ui/Dialog.svelte";
  import RichText from "../../ui/RichText.svelte";
  import TextButton from "../../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../../ui/button.constants";
  import { IconName } from "../../../lib/icons.constants";
  import StreamerImport from "../StreamerImport.svelte";

  // ! Adding one channel and importing many are one dialog: `start` is the tab it opens on.
  // `accounts`: where the channels go, all of them, the first one lending its follows.
  type ImportDialogPropsType = {
    open: boolean;
    accounts: AccountSnapshotType[];
    start: ImportSource;
    onclose: () => void;
  };

  let { open, accounts: targets, start, onclose }: ImportDialogPropsType = $props();

  let importer = $state<ReturnType<typeof StreamerImport>>();

  const importAction = $derived(importer?.primary() ?? null);

  const target = $derived(targets[0]);
  // ! A channel is already there only when every target lists it.
  const existing = $derived(
    target.settings.channel_points.streamers
      .map((s) => s.login)
      .filter((login) =>
        targets.every((a) => a.settings.channel_points.streamers.some((s) => s.login === login)),
      ),
  );

  const imported = (logins: string[], channels: ChannelType[]): void => {
    const into = targets.map((a) => a.id);
    onclose();

    if (logins.length === 0) {
      return;
    }

    rememberChannels(channels);

    const append = (settings: AccountSettingsType): void => {
      const points = settings.channel_points;

      for (const login of logins) {
        if (!points.streamers.some((item) => item.login === login)) {
          points.streamers.push(newStreamer(login));
        }
      }
    };

    // ! One channel added (the search tab) is named with its picture; several are counted.
    const one = logins.length === 1 ? channels.find((c) => c.login === logins[0]) : undefined;

    void changeAccounts(
      into,
      logins.length === 1
        ? streamerChange(ChangeKind.STREAMER_ADDED, {
            name: one?.display_name ?? logins[0],
            avatar: one?.avatar_url,
            channel: logins[0],
          })
        : streamersCounted(ChangeKind.STREAMERS_IMPORTED, logins.length),
      append,
    );
  };
</script>

<Dialog
  {open}
  title={start === ImportSource.SEARCH ? t.channel_points_add_title() : t.import_title()}
  wide={true}
  dismissible={true}
  dirty={importer?.edited() ?? false}
  busy={importAction?.busy ?? false}
  closeLabel={t.common_close()}
  {onclose}
>
  <div class="flex flex-col gap-3">
    <p class="text-hint text-muted-foreground" data-import-targets>
      <RichText
        text={t.import_add_text({
          accountCount: targets.length,
          account: peopleMarkers(0, targets.length),
        })}
        people={targets.map(accountPerson)}
      />
    </p>
    {#key start}
      <StreamerImport
        bind:this={importer}
        {target}
        owners={targets}
        {existing}
        onadd={imported}
        searchable={true}
        {start}
      />
    {/key}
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
    {#if importAction}
      <ActionButton
        icon={importAction.icon}
        label={importAction.label}
        widest={importAction.widest}
        busyLabel={importAction.busyLabel}
        busy={importAction.busy}
        disabled={importAction.disabled}
        variant={ButtonVariant.PRIMARY}
        size={ButtonSize.MD}
        type={ButtonType.BUTTON}
        onclick={importAction.run}
      />
    {:else}
      <TextButton
        label={t.import_add({ entryCount: strong(0) })}
        icon={IconName.PLUS}
        variant={ButtonVariant.PRIMARY}
        size={ButtonSize.MD}
        type={ButtonType.BUTTON}
        disabled={true}
      />
    {/if}
  {/snippet}
</Dialog>
