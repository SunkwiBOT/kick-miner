<script lang="ts">
  import { accountName } from "../../lib/accounts/account-name";
  import { cn } from "$lib/utils";
  import { PauseScope } from "../../lib/accounts/account-state.constants";
  import { userPaused } from "../../lib/accounts/account-state.utils";
  import { accountTotals, switchedMinerGroups } from "../../lib/accounts/accounts.utils";
  import { dropIdleReason, placeFacts, pointsIdleReason } from "../../lib/accounts/places.utils";
  import { AccountStatus } from "../../lib/bindings/AccountStatus";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import { MINER_ICONS, MINER_MEANINGS } from "../../lib/events/events.constants";
  import { miningBadgeText } from "../../lib/events/labels.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { app } from "../../lib/state/app.svelte";
  import { navigate } from "../../lib/state/router";
  import { PAGE_ICONS, Page } from "../../lib/state/state.constants";
  import { ticker } from "../../lib/state/ticker.svelte";
  import { accountAlert } from "../../platform/accounts";
  import { channelUrl } from "../../platform/links";
  import { PLATFORM_PLACES } from "../../platform/page-views";
  import AccountSlotsNotice from "../AccountSlotsNotice.svelte";
  import FreePlacesNotice from "../FreePlacesNotice.svelte";
  import DropNow from "../DropNow.svelte";
  import { CampaignRewards } from "../account/campaign-rewards.constants";
  import AccountHeading from "../ui/AccountHeading.svelte";
  import Badge from "../ui/Badge.svelte";
  import ChannelAvatar from "../ui/ChannelAvatar.svelte";
  import LinkPair from "../ui/LinkPair.svelte";
  import LinkTwin from "../ui/LinkTwin.svelte";
  import LiveText from "../ui/LiveText.svelte";
  import AccountAlertNotice from "../account/AccountAlertNotice.svelte";
  import PauseControl from "../ui/PauseControl.svelte";
  import PointsBalance from "../ui/PointsBalance.svelte";
  import RichText from "../ui/RichText.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import TextLink from "../ui/TextLink.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { LinkMark, LinkSize } from "../ui/link.constants";
  import { MenuAlign } from "../ui/menu.constants";
  import { AvatarSize } from "../ui/picture.constants";
  import type { Sortable } from "../ui/sortable.svelte";
  import { BalanceAlign } from "../ui/ui.constants";
  import AccountPickGrip from "./AccountPickGrip.svelte";
  import { fitHomeColumns } from "./home-list.utils";

  // ! `editing`: the « select / edit » mode, the only one showing each row's box and grip.
  type HomeListPropsType = {
    editing: boolean;
    sortable: Sortable<AccountSnapshotType>;
  };

  let { editing, sortable }: HomeListPropsType = $props();
</script>

<!-- ! One row per account: who it is, the Drop it farms as its « Now » block (its stream on that
     block's edge), the channels watched for their points, its totals (a column of their own when the row has
     the room, under the Drop otherwise), its buttons. A paused, signed-out or idle account says so
     across the Drop and points columns. -->
<div
  class="overflow-clip rounded-xl border bg-card"
  role="list"
  aria-label={t.nav_accounts()}
  data-home-list
  {@attach sortable.zone}
  {@attach fitHomeColumns}
>
  {#each sortable.entries as entry, index (entry.id)}
    {@const a = sortable.itemOf(entry) as AccountSnapshotType}
    {@const idle =
      a.slots.length === 0 ||
      a.status === AccountStatus.LOGIN_REQUIRED ||
      userPaused(a.settings, ticker.now)}
    {@const dropSlot = a.slots.find((slot) => slot.drop)}
    {@const pointsSlots = a.slots.filter((slot) => !slot.drop)}
    {@const facts = placeFacts(a, PLATFORM_PLACES)}
    {@const dropReason = dropSlot ? null : dropIdleReason(facts)}
    {@const alert = accountAlert(a)}
    <!-- ! Each row is its own container: lifted by a drag, it keeps its layout away from the list. -->
    <div
      class={cn("@container/home-list border-b last:border-b-0", sortable.rowClass(entry))}
      role="listitem"
      aria-label={accountName(a)}
      data-home-row={a.id}
    >
      <div
        class="grid grid-cols-[var(--home-account)_minmax(0,2fr)_minmax(0,1fr)_auto] items-center gap-x-4 gap-y-3 px-4 py-3 @[88rem]/home-list:grid-cols-[var(--home-account)_minmax(0,2fr)_minmax(0,1fr)_16rem_auto]"
        data-home-grid
      >
        <div
          class="pointer-events-none invisible absolute flex h-0 w-max flex-col items-start overflow-hidden"
          aria-hidden="true"
          data-home-account-size
        >
          <!-- ! With the pencil's room beside the name while it shows. -->
          <span class={["text-base font-semibold", editing && "pr-8"]}>{accountName(a)}</span>
          {#if a.nickname}<span class="text-hint">{a.display_name}</span>{/if}
          {#each switchedMinerGroups(a.settings) as kinds (kinds.join())}
            <Badge
              text={miningBadgeText(kinds)}
              meaning={MINER_MEANINGS[kinds[0]]}
              icon={MINER_ICONS[kinds[0]]}
            />
          {/each}
        </div>
        <div class="flex min-w-0 items-center gap-3" data-home-account>
          {#if editing}<AccountPickGrip account={a} {index} {sortable} />{/if}
          <div class="min-w-0 flex-1">
            <AccountHeading account={a} renaming={editing} />
          </div>
        </div>

        {#if idle}
          <div
            class="col-span-2 flex min-w-0 flex-wrap items-center gap-2.5 text-hint text-muted-foreground"
            data-home-idle
          >
            <AccountSlotsNotice account={a} />
          </div>
        {:else}
          {#if dropSlot || dropReason}
            <div class="flex min-w-0 items-center gap-3" data-home-drops>
              {#if dropSlot?.drop}
                <DropNow
                  account={a}
                  slot={dropSlot}
                  progress={dropSlot.drop}
                  rewards={CampaignRewards.STEP}
                  class="w-full"
                />
              {:else if dropReason}
                <span class="text-hint text-muted-foreground" data-home-reason>
                  <RichText text={dropReason} />
                </span>
              {/if}
            </div>
          {/if}
          <div
            class={[
              "@container/points flex min-w-0 items-center gap-3 self-stretch border-l pl-4",
              !dropSlot && !dropReason && "col-span-2",
            ]}
            data-home-points
          >
            {#if pointsSlots.length > 0}
              <div
                class={[
                  "grid min-w-0 flex-1 items-center gap-3",
                  pointsSlots.length > 1 && "@[17rem]/points:grid-cols-2",
                ]}
              >
                {#each pointsSlots as slot (slot.channel.id + slot.purpose.kind)}
                  <span
                    class="flex min-w-0 items-center gap-2 @[17rem]/points:[&:nth-child(2)]:border-l @[17rem]/points:[&:nth-child(2)]:pl-3"
                  >
                    <LinkPair>
                      <LinkTwin
                        target={{ url: channelUrl(slot.channel.login) }}
                        live={slot.channel.live}
                      >
                        <ChannelAvatar
                          url={slot.channel.avatar_url}
                          name={slot.channel.display_name}
                          size={AvatarSize.LG}
                          live={slot.channel.live}
                        />
                      </LinkTwin>
                      <span class="flex min-w-0 flex-col items-start gap-0.5">
                        <TextLink
                          text={slot.channel.display_name}
                          target={{ url: channelUrl(slot.channel.login), mark: LinkMark.END }}
                          size={LinkSize.SM}
                        />
                        {#if slot.points}<PointsBalance
                            login={slot.channel.login}
                            balance={slot.points.balance}
                            earned={slot.points.earned_session}
                            align={BalanceAlign.START}
                          />{/if}
                      </span>
                    </LinkPair>
                  </span>
                {/each}
              </div>
            {/if}
            {#if pointsSlots.length === 0}
              <span class="min-w-0 flex-1 text-hint text-muted-foreground" data-home-reason>
                <RichText text={pointsIdleReason(facts)} />
              </span>
            {/if}
            <FreePlacesNotice account={a} help />
          </div>
        {/if}

        <div
          class="col-[2/-1] row-start-2 flex flex-wrap gap-x-4 gap-y-1 text-hint text-muted-foreground tabular-nums @[88rem]/home-list:col-[4/5] @[88rem]/home-list:row-start-1 @[88rem]/home-list:flex-col @[88rem]/home-list:self-stretch @[88rem]/home-list:justify-center @[88rem]/home-list:border-l @[88rem]/home-list:pl-4"
          data-home-totals
        >
          {#each accountTotals(a) as live, position (position)}<LiveText {live} />{/each}
        </div>

        <div
          class="col-start-4 row-start-1 flex shrink-0 items-center gap-2 @[88rem]/home-list:col-start-5"
        >
          {#if a.status === AccountStatus.LOGIN_REQUIRED}
            <TextButton
              label={t.accounts_login_again()}
              icon={IconName.LOG_IN}
              variant={ButtonVariant.PRIMARY}
              size={ButtonSize.MD}
              type={ButtonType.BUTTON}
              disabled={false}
              onclick={() => (app.loginDialog = true)}
            />
          {:else}
            <PauseControl accounts={[a]} scope={PauseScope.ACCOUNT} align={MenuAlign.RIGHT} />
          {/if}
          <TextButton
            label={t.home_open()}
            icon={PAGE_ICONS[Page.ACCOUNT]}
            variant={ButtonVariant.OUTLINE}
            size={ButtonSize.MD}
            type={ButtonType.BUTTON}
            disabled={false}
            onclick={() => navigate(Page.ACCOUNT, a.id)}
          />
        </div>

        {#if alert}
          <div class="col-span-full">
            <AccountAlertNotice account={a} {alert} />
          </div>
        {/if}
        {#if !idle}
          <div
            class="col-span-full flex flex-wrap items-center gap-2.5 text-hint text-muted-foreground empty:hidden"
          >
            <AccountSlotsNotice account={a} />
          </div>
        {/if}
      </div>
    </div>
  {/each}
</div>
