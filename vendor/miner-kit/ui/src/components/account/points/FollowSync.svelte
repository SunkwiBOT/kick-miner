<script lang="ts">
  import { saveSwitch, saveValue } from "../../../lib/accounts/farm-edits";
  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import { CommandName } from "../../../lib/bindings/CommandName";
  import type { FollowSyncInterval } from "../../../lib/bindings/FollowSyncInterval";
  import { accountChannel, ensureChannels } from "../../../lib/channels/channels.svelte";
  import { number } from "../../../lib/format.utils";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { IconName } from "../../../lib/icons.constants";
  import { FOLLOW_SYNC_INTERVALS } from "../../../lib/points/follow-sync.utils";
  import { app } from "../../../lib/state/app.svelte";
  import { refresh, run } from "../../../lib/state/session";
  import { ToastKind } from "../../../lib/state/state.constants";
  import { ticker } from "../../../lib/state/ticker.svelte";
  import { toast } from "../../../lib/state/toasts";
  import { accountPerson, personMarker, strong } from "../../../lib/text.utils";
  import { relativeTime } from "../../../lib/time/time.utils";
  import { APP_TITLE } from "../../../platform/platform.constants";
  import ActionButton from "../../ui/ActionButton.svelte";
  import ChannelLink from "../../ui/ChannelLink.svelte";
  import Icon from "../../ui/Icon.svelte";
  import OverflowNames from "../../ui/OverflowNames.svelte";
  import RichText from "../../ui/RichText.svelte";
  import Select from "../../ui/Select.svelte";
  import Setting from "../../ui/Setting.svelte";
  import SwitchedPart from "../../ui/SwitchedPart.svelte";
  import TextButton from "../../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../../ui/button.constants";
  import { MenuAlign } from "../../ui/menu.constants";
  import { AvatarSize } from "../../ui/picture.constants";
  import FollowOptionsDialog from "./FollowOptionsDialog.svelte";

  // ! « Add the channels I follow », under the page's master switch: how often the followed
  // channels are read, what the last read changed, and the options every channel it adds takes.
  type FollowSyncPropsType = { account: AccountSnapshotType };

  let { account }: FollowSyncPropsType = $props();

  const SHOWN_CHANNELS = 5;

  const sync = $derived(account.settings.channel_points.follow_sync);
  const view = $derived(account.follow_sync);
  const last = $derived(view.last);
  const moves = $derived(
    last && !last.failed
      ? [
          { label: t.follow_sync_added(), logins: last.added },
          { label: t.follow_sync_removed(), logins: last.removed },
        ].filter((move) => move.logins.length > 0)
      : [],
  );

  let asked = $state(false);
  let editing = $state(false);

  $effect(() => {
    ensureChannels(
      moves
        .flatMap((move) => move.logins.slice(0, SHOWN_CHANNELS))
        .filter((login) => !accountChannel(account, login)),
    );
  });

  const readNow = async (): Promise<void> => {
    const { id } = account;
    const before = last?.at;

    asked = true;

    if (await run({ command: CommandName.SYNC_FOLLOWS, account_id: id })) {
      await refresh();

      const read = app.snapshot?.accounts.find((item) => item.id === id);
      const outcome = read?.follow_sync.last;

      if (read && outcome && outcome.at !== before && !outcome.failed) {
        toast(ToastKind.SUCCESS, t.follow_sync_toast_title(), {
          description: t.follow_sync_toast({
            account: personMarker(0),
            added: strong(number(outcome.added.length)),
            removed: strong(number(outcome.removed.length)),
          }),
          people: [accountPerson(read)],
        });
      }
    }

    asked = false;
  };
</script>

<div class="border-t" data-follow-sync>
  <Setting
    title={t.follow_sync_title()}
    info={t.follow_sync_info()}
    description={t.follow_sync_hint()}
    checked={sync.enabled}
    disabled={false}
    onchange={(on) =>
      void saveSwitch(
        account,
        t.follow_sync_title(),
        on,
        (settings) => (settings.channel_points.follow_sync.enabled = on),
      )}
  />
  <div class="mb-3 rounded-lg border bg-muted/35 p-3" data-follow-sync-options>
    <SwitchedPart on={sync.enabled} class="flex flex-col gap-3">
      <div class="flex flex-wrap items-center gap-x-4 gap-y-2.5">
        <span class="flex flex-wrap items-center gap-2 text-sm">
          <span>{t.follow_sync_interval()}</span>
          <span class="w-48">
            <Select
              value={sync.interval}
              options={Object.entries(FOLLOW_SYNC_INTERVALS).map(([value, label]) => ({
                value: value as FollowSyncInterval,
                label: label(),
              }))}
              label={t.follow_sync_interval()}
              align={MenuAlign.LEFT}
              onchange={(interval) =>
                void saveValue(
                  account,
                  t.follow_sync_title(),
                  FOLLOW_SYNC_INTERVALS[interval](),
                  (settings) => (settings.channel_points.follow_sync.interval = interval),
                )}
            />
          </span>
        </span>
        {#if sync.enabled}<span class="ml-auto max-sm:ml-0">
            <ActionButton
              icon={IconName.REFRESH}
              label={t.follow_sync_now()}
              busyLabel={t.common_refreshing()}
              busy={asked || view.running}
              disabled={false}
              variant={ButtonVariant.OUTLINE}
              size={ButtonSize.MD}
              type={ButtonType.BUTTON}
              onclick={readNow}
            />
          </span>{/if}
      </div>
      {#if sync.enabled}<div
          class="flex flex-col gap-2 border-t pt-3 text-hint text-muted-foreground"
          role="status"
          data-follow-sync-result
        >
          {#if asked || view.running}
            <span>{t.follow_sync_running()}</span>
          {:else if !last}
            <span>{t.follow_sync_pending()}</span>
          {:else if last.failed}
            <span class="flex items-start gap-2 text-warning-emphasis">
              <Icon name={IconName.ALERT} size={14} class="mt-0.5 shrink-0" />
              <span>
                <RichText
                  text={t.follow_sync_failed({ time: strong(relativeTime(last.at, ticker.now)) })}
                />
              </span>
            </span>
          {:else}
            <span>
              <RichText
                text={t.follow_sync_result({
                  time: strong(relativeTime(last.at, ticker.now)),
                  added: strong(number(last.added.length)),
                  removed: strong(number(last.removed.length)),
                })}
              />
            </span>
            {#if last.capped_at !== undefined}<span data-follow-sync-capped>
                <RichText
                  text={t.follow_sync_capped({
                    app: APP_TITLE,
                    max: strong(number(last.capped_at)),
                  })}
                />
              </span>{/if}
            {#each moves as move (move.label)}
              <span class="flex flex-wrap items-center gap-x-2.5 gap-y-1.5 text-xs">
                {move.label}
                <OverflowNames
                  items={move.logins}
                  shown={SHOWN_CHANNELS}
                  title={move.label}
                  key={(login) => login}
                  words={(login) => [login, accountChannel(account, login)?.display_name ?? login]}
                  class="gap-x-2.5 gap-y-1"
                  onshow={ensureChannels}
                >
                  {#snippet item(login)}
                    {@const channel = accountChannel(account, login)}
                    <span class="inline-flex items-center font-medium">
                      <ChannelLink
                        {login}
                        name={channel?.display_name ?? login}
                        avatar={channel?.avatar_url}
                        size={AvatarSize.XS}
                      />
                    </span>
                  {/snippet}
                </OverflowNames>
              </span>
            {/each}
          {/if}
        </div>{/if}
      <div
        class="flex flex-wrap items-center gap-x-6 gap-y-2.5 border-t pt-3"
        data-follow-sync-channels
      >
        <span class="flex min-w-60 flex-1 flex-col gap-0.5">
          <span class="text-sm font-medium">{t.follow_sync_options()}</span>
          <span class="text-hint text-muted-foreground">{t.follow_sync_options_hint()}</span>
        </span>
        <TextButton
          label={t.common_edit()}
          icon={IconName.EDIT}
          variant={ButtonVariant.OUTLINE}
          size={ButtonSize.MD}
          type={ButtonType.BUTTON}
          disabled={false}
          onclick={() => (editing = true)}
        />
      </div>
    </SwitchedPart>
  </div>
</div>

<FollowOptionsDialog open={editing} {account} onclose={() => (editing = false)} />
