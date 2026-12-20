<script lang="ts">
  import { cn } from "$lib/utils";
  import { PauseScope } from "../../lib/accounts/account-state.constants";
  import { userPaused } from "../../lib/accounts/account-state.utils";
  import { dropIdleReason, placeFacts, pointsIdleReason } from "../../lib/accounts/places.utils";
  import { AccountStatus } from "../../lib/bindings/AccountStatus";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import { number } from "../../lib/format.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { app } from "../../lib/state/app.svelte";
  import { navigate } from "../../lib/state/router";
  import { PAGE_ICONS, Page } from "../../lib/state/state.constants";
  import { ticker } from "../../lib/state/ticker.svelte";
  import { strong } from "../../lib/text.utils";
  import { accountAlert } from "../../platform/accounts";
  import { channelUrl } from "../../platform/links";
  import { PLATFORM_PLACES } from "../../platform/page-views";
  import AccountSlotsNotice from "../AccountSlotsNotice.svelte";
  import FreePlacesNotice from "../FreePlacesNotice.svelte";
  import DropRewardBox from "../DropRewardBox.svelte";
  import AccountHeading from "../ui/AccountHeading.svelte";
  import ChannelAvatar from "../ui/ChannelAvatar.svelte";
  import LinkPair from "../ui/LinkPair.svelte";
  import LinkTwin from "../ui/LinkTwin.svelte";
  import Notice from "../ui/Notice.svelte";
  import PauseControl from "../ui/PauseControl.svelte";
  import PointsBalance from "../ui/PointsBalance.svelte";
  import RichText from "../ui/RichText.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import TextLink from "../ui/TextLink.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { LinkMark, LinkSize } from "../ui/link.constants";
  import { MenuAlign } from "../ui/menu.constants";
  import { AvatarSize } from "../ui/picture.constants";
  import { sortableSlide, type Sortable } from "../ui/sortable.svelte";
  import { BalanceAlign, NoticeTone } from "../ui/ui.constants";
  import AccountPickGrip from "./AccountPickGrip.svelte";
  import { fitHomeColumns } from "./home-list.utils";

  // ! `editing`: the « select / edit » mode, the only one showing each row's box and grip.
  type HomeListPropsType = {
    editing: boolean;
    sortable: Sortable<AccountSnapshotType>;
  };

  let { editing, sortable }: HomeListPropsType = $props();
</script>

<!-- ! One row per account: who it is, the Drop it farms, every channel it watches (the Drop's
     first, then those watched for their points), its totals (a column of their own when the row has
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
    {@const channels = [...a.slots.filter((slot) => slot.drop), ...pointsSlots]}
    {@const facts = placeFacts(a, PLATFORM_PLACES)}
    {@const dropReason = dropSlot ? null : dropIdleReason(facts)}
    {@const alert = accountAlert(a)}
    <!-- ! Each row is its own container: lifted by a drag, it keeps its layout away from the list. -->
    <div
      class={cn("@container/home-list border-b last:border-b-0", sortable.rowClass(entry))}
      role="listitem"
      aria-label={a.display_name}
      data-home-row={a.id}
      animate:sortableSlide={{ sortable, id: entry.id }}
    >
      <div
        class="grid grid-cols-[var(--home-account)_minmax(0,1fr)_var(--home-points,minmax(0,1fr))_auto] items-center gap-x-4 gap-y-3 px-4 py-3 @[88rem]/home-list:grid-cols-[var(--home-account)_minmax(0,1fr)_var(--home-points,minmax(0,1fr))_auto_auto] in-data-home-measure:grid-cols-[max-content_max-content_max-content_auto] @[88rem]/home-list:in-data-home-measure:grid-cols-[max-content_max-content_max-content_auto_auto]"
        data-home-grid
      >
        <div
          class="flex min-w-0 items-center gap-3 in-data-home-measure:justify-self-start"
          data-home-account
        >
          {#if editing}<AccountPickGrip account={a} {index} {sortable} />{/if}
          <div class="min-w-0 flex-1">
            <AccountHeading account={a} />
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
          {#if dropSlot?.drop || dropReason}
            <div
              class="flex min-w-0 items-center in-data-home-measure:justify-self-start"
              data-home-drops
            >
              {#if dropSlot?.drop}
                <DropRewardBox
                  account={a}
                  progress={dropSlot.drop}
                  miner={dropSlot.miner}
                  campaignName={true}
                  disabled={false}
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
              "flex min-w-0 items-center gap-3 self-stretch border-l pl-4 in-data-home-measure:justify-self-start",
              !dropSlot?.drop && !dropReason && "col-span-2",
            ]}
            data-home-points
          >
            {#if channels.length > 0}
              <div
                class={[
                  "grid min-w-0 flex-1 items-center gap-3",
                  channels.length > 1 ? "grid-cols-2" : "grid-cols-1",
                ]}
              >
                {#each channels as slot (slot.channel.id + slot.purpose.kind)}
                  <span
                    class="flex min-w-0 items-center gap-2 [&:nth-child(2)]:border-l [&:nth-child(2)]:pl-3"
                  >
                    <LinkPair>
                      <LinkTwin
                        target={{ url: channelUrl(slot.channel.login) }}
                        live={slot.channel.live}
                      >
                        <ChannelAvatar
                          url={slot.channel.avatar_url}
                          name={slot.channel.display_name}
                          size={AvatarSize.MD}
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
          class="col-[2/4] row-start-2 flex flex-wrap gap-x-4 gap-y-1 text-hint text-muted-foreground tabular-nums @[88rem]/home-list:col-[4/5] @[88rem]/home-list:row-start-1 @[88rem]/home-list:flex-col @[88rem]/home-list:self-stretch @[88rem]/home-list:justify-center @[88rem]/home-list:border-l @[88rem]/home-list:pl-4"
          data-home-totals
        >
          <RichText
            text={t.accounts_stats_drops({ dropCount: strong(number(a.stats.drops_claimed)) })}
          />
          <RichText
            text={t.accounts_stats_points({ pointCount: strong(number(a.stats.points_earned)) })}
          />
          <RichText
            text={t.accounts_stats_minutes({
              watchedMinutes: strong(number(a.stats.minutes_watched)),
            })}
          />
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
            <Notice tone={NoticeTone.DANGER} text={alert} />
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
