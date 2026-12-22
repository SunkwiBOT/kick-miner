<script lang="ts">
  import type { ImportActionType } from "../../lib/accounts/import.svelte";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import type { ChannelType } from "../../lib/bindings/ChannelType";
  import type { StreamerSettingsType } from "../../lib/bindings/StreamerSettingsType";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { personMarker } from "../../lib/text.utils";
  import StreamerImport from "../account/StreamerImport.svelte";
  import ConfirmDialog from "../ui/ConfirmDialog.svelte";
  import RichText from "../ui/RichText.svelte";
  import { isLive } from "../../lib/channels/channels.svelte";
  import ChannelLink from "../ui/ChannelLink.svelte";
  import ChipRemoveButton from "../ui/ChipRemoveButton.svelte";
  import NameList from "../ui/NameList.svelte";
  import { ButtonVariant } from "../ui/button.constants";
  import { NameListKind } from "../ui/link.constants";
  import { AvatarSize } from "../ui/picture.constants";

  type SetupStreamersStepPropsType = {
    account: AccountSnapshotType;
    owners: AccountSnapshotType[];
    streamers: StreamerSettingsType[];
    channelFor: (login: string) => ChannelType | undefined;
    onadd: (logins: string[], channels: ChannelType[]) => void;
    onremove: (login: string) => void;
  };

  let { account, owners, streamers, channelFor, onadd, onremove }: SetupStreamersStepPropsType =
    $props();

  let removing = $state<string | null>(null);
  let importer = $state<ReturnType<typeof StreamerImport>>();

  const removingChannel = $derived(removing ? channelFor(removing) : undefined);

  const confirmRemove = (): void => {
    const login = removing;

    removing = null;

    if (login !== null) {
      onremove(login);
    }
  };

  export const importAction = (): ImportActionType | null => importer?.primary() ?? null;
</script>

{#if streamers.length === 0}
  <p class="text-hint text-muted-foreground"><RichText text={t.login_setup_streamers_empty()} /></p>
{:else}
  <NameList kind={NameListKind.WRAP} class="gap-x-4 gap-y-2 text-hint">
    {#each streamers as streamer (streamer.login)}
      {@const channel = channelFor(streamer.login)}
      {@const name = channel?.display_name ?? streamer.login}
      <li class="inline-flex min-w-0 items-center gap-1">
        <ChannelLink
          login={streamer.login}
          {name}
          avatar={channel?.avatar_url}
          size={AvatarSize.SM}
          live={isLive(streamer.login)}
        />
        <ChipRemoveButton {name} iconSize={11} onclick={() => (removing = streamer.login)} />
      </li>
    {/each}
  </NameList>
{/if}
<StreamerImport
  bind:this={importer}
  target={account}
  {owners}
  existing={streamers.map((s) => s.login)}
  {onadd}
  searchable={true}
/>

<ConfirmDialog
  open={removing !== null}
  title={t.confirm_remove_streamer_title()}
  text={t.confirm_remove_setup_streamer_text({ streamer: personMarker(0) })}
  people={[
    {
      name: removingChannel?.display_name ?? removing ?? "",
      avatar: removingChannel?.avatar_url,
      channel: removing,
    },
  ]}
  confirmLabel={t.confirm_remove()}
  busyLabel={t.confirm_removing()}
  confirmIcon={IconName.TRASH}
  confirmVariant={ButtonVariant.DANGER}
  busy={false}
  onconfirm={confirmRemove}
  oncancel={() => (removing = null)}
/>
