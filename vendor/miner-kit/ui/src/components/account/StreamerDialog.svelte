<script lang="ts">
  import { untrack } from "svelte";

  import {
    copyOptions,
    differingOptions,
    STREAMER_OPTIONS,
  } from "../../lib/accounts/options.utils";
  import { activeValue } from "../../lib/accounts/predictions.utils";
  import { streamerView } from "../../lib/accounts/streamer-view.utils";
  import { lookupChannel } from "../../lib/api/client";
  import { sameValue } from "../../lib/compare.utils";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import type { ChannelType } from "../../lib/bindings/ChannelType";
  import type { StreamerSettingsType } from "../../lib/bindings/StreamerSettingsType";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { announceChange, changedWhenSaved, streamerChange } from "../../lib/state/bulk.svelte";
  import { ChangeKind } from "../../lib/state/state.constants";
  import { updateAccountSettings } from "../../lib/state/account-settings.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import StreamerChannelCard from "./StreamerChannelCard.svelte";
  import StreamerOptions from "./StreamerOptions.svelte";
  import VirtualStrategies from "./points/VirtualStrategies.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { IconName } from "../../lib/icons.constants";

  // ! A listed channel's own options; channels are added from the import dialog's tabs.
  type StreamerDialogPropsType = {
    open: boolean;
    account: AccountSnapshotType;
    login: string;
    known: ChannelType | undefined;
    onclose: () => void;
  };

  let { open, account, login, known, onclose }: StreamerDialogPropsType = $props();

  let channel = $state<ChannelType | null>(null);
  let draft = $state<StreamerSettingsType | null>(null);
  let opened = $state<StreamerSettingsType | null>(null);
  const dirty = $derived(!sameValue(draft, opened));
  const view = $derived(streamerView(account, login));
  // ! The saved limit, not the draft's: what the bets were stopped at.
  const stopped = $derived.by(() => {
    const saved = account.settings.channel_points.streamers.find((s) => s.login === login);
    const limit = saved ? activeValue(saved.predictions, "loss_limit") : null;

    return view?.bet_loss?.stopped_at && limit !== null
      ? { accountId: account.id, lost: view.bet_loss.lost, limit }
      : undefined;
  });

  const lookUp = async (wanted: string): Promise<void> => {
    try {
      const found = await lookupChannel(wanted);

      if (open && login === wanted) {
        channel = found;
      }
    } catch (e: unknown) {
      // ! Without an answer, the card names the streamer by login.
    }
  };

  $effect(() => {
    if (!open) {
      return;
    }

    untrack(() => {
      const current = account.settings.channel_points.streamers.find((s) => s.login === login);

      draft = current ? $state.snapshot(current) : null;
      opened = current ? $state.snapshot(current) : null;
      channel = known ?? null;

      if (!known) {
        void lookUp(login);
      }
    });
  });

  const save = (): void => {
    if (!draft) {
      return;
    }

    const next = $state.snapshot(draft);
    const subject = {
      avatar: channel?.avatar_url,
      name: channel?.display_name ?? next.login,
      channel: next.login,
    };

    const before = account.settings.channel_points.streamers.find((s) => s.login === next.login);
    const options = before ? differingOptions(before, next, STREAMER_OPTIONS) : STREAMER_OPTIONS;
    const saved = updateAccountSettings(account.id, (settings) => {
      const index = settings.channel_points.streamers.findIndex((s) => s.login === next.login);

      if (index >= 0) {
        settings.channel_points.streamers[index] = next;
      }
    });

    const said = streamerChange(ChangeKind.STREAMER_EDITED, subject);

    // ! The virtual strategies stay the channel's own: alone, they leave nothing to apply elsewhere.
    if (options.length === 0) {
      void saved.then((done) => {
        if (done) {
          announceChange([account.id], said);
        }
      });
    } else {
      void changedWhenSaved(saved, account.id, said, (settings) => {
        const target = settings.channel_points.streamers.find((s) => s.login === next.login);

        if (target) {
          copyOptions(next, target, options);
        }
      });
    }

    onclose();
  };
</script>

<Dialog
  {open}
  title={t.streamer_edit_title()}
  wide={draft !== null}
  dismissible={true}
  {dirty}
  busy={false}
  closeLabel={t.common_close()}
  {onclose}
>
  <div class="flex flex-col gap-4">
    <StreamerChannelCard {channel} name={channel?.display_name ?? login} />

    {#if draft}
      <StreamerOptions bind:options={draft} lost={view?.bet_loss?.lost} {stopped} />
      <div class="@container">
        <VirtualStrategies
          accountId={account.id}
          bind:streamer={draft}
          results={view?.virtual_results ?? []}
        />
      </div>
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
    {#if draft}
      <TextButton
        label={t.common_save()}
        icon={IconName.CHECK}
        variant={ButtonVariant.PRIMARY}
        size={ButtonSize.MD}
        type={ButtonType.BUTTON}
        disabled={false}
        onclick={save}
      />
    {/if}
  {/snippet}
</Dialog>
