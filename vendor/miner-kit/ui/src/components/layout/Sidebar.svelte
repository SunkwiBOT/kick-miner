<script lang="ts">
  import { accountName } from "../../lib/accounts/account-name";
  import type { Snippet } from "svelte";

  import TextButton from "../ui/TextButton.svelte";
  import { cn } from "$lib/utils";
  import { runningCampaigns } from "../../lib/catalogue/timeline.utils";
  import { catalogue } from "../../lib/catalogue/catalogue.svelte";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { REPO_URL } from "../../platform/platform.constants";
  import { BETA_PAGES, PAGE_ICONS, Page } from "../../lib/state/state.constants";
  import ExternalAnchor from "../ui/ExternalAnchor.svelte";
  import LinkText from "../ui/LinkText.svelte";
  import { app } from "../../lib/state/app.svelte";
  import { type NavItemType, withPlatformItems } from "../../lib/state/page-views";
  import {
    PLATFORM_ACCOUNT_VIEWS,
    PLATFORM_CATALOGUE_KINDS,
    PLATFORM_PAGE_VIEWS,
  } from "../../platform/page-views";
  import { isAccountPage, navigate } from "../../lib/state/router";
  import { sidebar, toggleSidebarRail } from "../../lib/state/sidebar.svelte";
  import { ticker } from "../../lib/state/ticker.svelte";
  import { number } from "../../lib/format.utils";
  import { escapeEmphasis, strong } from "../../lib/text.utils";
  import { ACCOUNT_STATE_AURA_CLASSES } from "../../lib/accounts/account-state.constants";
  import { AccountState } from "../../lib/bindings/AccountState";
  import { accountState } from "../../lib/accounts/account-state.utils";
  import AccountStateIcon from "../ui/AccountStateIcon.svelte";
  import AppLogo from "../ui/AppLogo.svelte";
  import Avatar from "../ui/Avatar.svelte";
  import Badge from "../ui/Badge.svelte";
  import { BadgeSize } from "../ui/badge.constants";
  import BetaBadge from "../ui/BetaBadge.svelte";
  import Icon from "../ui/Icon.svelte";
  import IconButton from "../ui/IconButton.svelte";
  import TextLink from "../ui/TextLink.svelte";
  import Tip from "../ui/Tip.svelte";
  import { AvatarSize } from "../ui/picture.constants";
  import { BadgeMeaning } from "../../lib/badge-meanings.constants";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { IconName } from "../../lib/icons.constants";
  import { LinkMark, LinkRest, LinkSize, LinkTone } from "../ui/link.constants";
  import { edgeFade } from "../ui/edge-fade.utils";
  import { APP_TITLE } from "../../platform/platform.constants";
  import PoweredBy from "./PoweredBy.svelte";

  type TriggerPropsType = Record<string, unknown>;

  // ! Only the wide layout's own sidebar folds to a rail; the mobile drawer always shows names.
  type SidebarPropsType = { controls?: Snippet; collapsible?: boolean };

  let { controls, collapsible = false }: SidebarPropsType = $props();

  const rail = $derived(collapsible && sidebar.rail);

  const accounts = $derived(app.snapshot?.accounts ?? []);

  const inAccount = $derived(isAccountPage(app.page));

  // ! A chevron opens another account's pages without leaving the page; any navigation folds the
  // list back to the account shown (or the first one).
  let opened = $state<string | null | undefined>(undefined);

  $effect(() => {
    void app.selectedAccount;
    void app.page;
    opened = undefined;
  });

  const expandedId = $derived.by(() => {
    if (rail) {
      return inAccount ? app.selectedAccount : null;
    }

    return opened !== undefined ? opened : (app.selectedAccount ?? accounts[0]?.id ?? null);
  });

  // ! Another account opens on the page shown, its overview from any page outside an account.
  const openAccount = (id: string): void =>
    navigate(isAccountPage(app.page) ? app.page : Page.ACCOUNT, id);

  const main = $derived<NavItemType[]>(
    withPlatformItems(
      [
        { page: Page.HOME, label: t.nav_home() },
        {
          page: Page.CATALOGUE,
          label: t.nav_catalogue(),
          count:
            runningCampaigns(catalogue.campaigns, ticker.now).length +
            PLATFORM_CATALOGUE_KINDS.reduce(
              (sum, kind) => (kind.apart ? sum : sum + kind.count()),
              0,
            ),
        },
        { page: Page.HISTORY, label: t.nav_history() },
        { page: Page.STATS, label: t.nav_stats() },
        { page: Page.SETTINGS, label: t.nav_settings() },
      ],
      PLATFORM_PAGE_VIEWS,
    ),
  );

  const sub = $derived<NavItemType[]>(
    withPlatformItems(
      [
        { page: Page.ACCOUNT, label: t.nav_account_overview() },
        { page: Page.ACCOUNT_DROPS, label: t.nav_account_drops() },
        { page: Page.ACCOUNT_POINTS, label: t.nav_account_channel_points() },
        { page: Page.ACCOUNT_HISTORY, label: t.nav_account_history() },
        { page: Page.ACCOUNT_SETTINGS, label: t.nav_account_settings() },
      ],
      PLATFORM_ACCOUNT_VIEWS,
    ),
  );

  const itemClass = (active: boolean, nested: boolean): string =>
    cn(
      "relative flex w-full gap-2.5 rounded-md border border-transparent px-2.5 text-left text-sidebar-foreground/85 transition-colors hover:bg-sidebar-accent hover:text-sidebar-accent-foreground",
      // ! A nested label wraps: its icon stays on its first line, whatever the lines below.
      nested ? "min-h-8 items-start py-0.5 text-hint" : "min-h-9 items-center text-nav",
      rail && "justify-center px-0",
      active &&
        "border-primary/50 bg-primary/15 font-semibold text-link hover:bg-primary/15 hover:text-link",
    );

  const navActive = (page: Page): boolean =>
    app.page === page || (page === Page.STATS && app.page === Page.STATS_STREAMER);

  const RAIL_COUNT_MAX = 99;

  // ! The rail's corner badge stays small: past two digits it says "99+", the tooltip says the count.
  const railCount = (count: number): string =>
    count > RAIL_COUNT_MAX ? `${number(RAIL_COUNT_MAX)}+` : number(count);

  const railName = (item: NavItemType): string[] =>
    [
      item.label,
      item.count ? number(item.count) : null,
      BETA_PAGES.has(item.page) ? t.common_beta() : null,
    ]
      .filter((part): part is string => part !== null)
      .map(escapeEmphasis);
</script>

<!-- ! In the rail every name moves to an instant tooltip and stays the control's accessible name. -->
{#snippet named(text: string | string[], body: Snippet<[TriggerPropsType]>)}
  {#if rail}
    <Tip {text}>
      {#snippet children(props)}{@render body(props)}{/snippet}
    </Tip>
  {:else}
    {@render body({})}
  {/if}
{/snippet}

<!-- ! Painted after the page: its accounts' lights always move, each a layer of its own, and the
browser compares all it paints after them with each one, on every frame of a scroll. -->
<nav
  class="relative z-1 flex min-h-0 flex-col border-r bg-sidebar text-sidebar-foreground"
  aria-label={t.nav_main()}
>
  <div
    class={cn(
      "flex min-h-0 flex-1 flex-col gap-0.5 overflow-x-hidden overflow-y-auto py-3",
      rail ? "px-2" : "px-2.5",
    )}
    {@attach edgeFade}
  >
    <div class={cn("mb-2 flex items-center gap-1", rail && "flex-col")}>
      <ExternalAnchor
        url={REPO_URL}
        class={cn(
          "group/link flex min-w-0 flex-1 items-center gap-2.5 rounded-md border border-transparent py-1.5 text-nav-title leading-tight no-underline hover:border-border hover:bg-sidebar-accent",
          rail ? "justify-center px-1" : "px-2",
        )}
      >
        <AppLogo class="size-8" />
        <span class={rail ? "sr-only" : "contents"}>
          <LinkText
            text={APP_TITLE}
            mark={LinkMark.END}
            size={LinkSize.MD}
            tone={LinkTone.BRAND}
            rest={LinkRest.PLAIN}
            fit={false}
          />
        </span>
      </ExternalAnchor>
      {#if collapsible}
        <!-- ! The ghost variant fills only an expanded trigger (`aria-expanded`): this toggle wears that fill in both states. -->
        <IconButton
          icon={rail ? IconName.PANEL_OPEN : IconName.PANEL_CLOSE}
          label={rail ? t.nav_rail_expand() : t.nav_rail_collapse()}
          expanded={!rail}
          busy={false}
          disabled={false}
          variant={ButtonVariant.GHOST}
          size={ButtonSize.MD}
          class="shrink-0 bg-muted text-foreground"
          onclick={toggleSidebarRail}
        />
      {/if}
    </div>
    {#each main as item (item.page)}
      {#snippet mainBody(props: TriggerPropsType)}
        <button
          {...props}
          class={itemClass(navActive(item.page), false)}
          type="button"
          aria-current={navActive(item.page) ? "page" : undefined}
          onclick={() => navigate(item.page)}
        >
          <span class="relative flex shrink-0">
            <Icon name={PAGE_ICONS[item.page]} size={18} />
            {#if rail && item.count}<span
                aria-hidden="true"
                class="pointer-events-none absolute -top-[7px] -right-3 flex rounded-full bg-sidebar ring-2 ring-sidebar"
              >
                <Badge
                  text={railCount(item.count)}
                  meaning={BadgeMeaning.COUNT}
                  size={BadgeSize.BUBBLE}
                />
              </span>{/if}
          </span><span class={rail ? "sr-only" : "truncate"}>
            {item.label}{#if rail && item.count}&nbsp;{number(item.count)}{/if}
          </span>
          {#if BETA_PAGES.has(item.page) && !rail}<BetaBadge />{/if}
          {#if item.count && !rail}<span class="ml-auto flex">
              <Badge text={strong(number(item.count))} meaning={BadgeMeaning.COUNT} />
            </span>{/if}
        </button>
      {/snippet}
      {@render named(railName(item), mainBody)}
    {/each}

    <div class="flex flex-col gap-0.5">
      {#if rail}
        <div class="mx-1 mt-3 mb-2 h-px bg-border" role="separator"></div>
        <span class="sr-only">{t.nav_accounts()}</span>
      {:else}
        <div class="flex min-h-7 items-center gap-1 pt-2 pr-0.5 pb-0.5 pl-2.5">
          <span class="flex-1 text-tiny font-bold tracking-wider text-muted-foreground uppercase">
            {t.nav_accounts()}
          </span>
        </div>
      {/if}
      <div class="flex flex-col gap-0.5">
        {#each accounts as a, index (a.id)}
          {@const selected = a.id === expandedId}
          {@const rowState = accountState(a, ticker.now)}
          {#snippet accountContent()}
            <span
              class={cn("account-aura", ACCOUNT_STATE_AURA_CLASSES[rowState])}
              data-rail={rail ? "" : undefined}
              data-running={rowState === AccountState.RUNNING ? "" : undefined}
              style:--row={index}
              aria-hidden="true"
            >
              <span></span>
            </span>
            <Avatar url={a.avatar_url} name={accountName(a)} size={AvatarSize.SM} />
            <span class={rail ? "sr-only" : "truncate"}>{accountName(a)}</span>
            <span
              class={rail
                ? cn(
                    "absolute right-0 bottom-0 flex rounded-full p-px",
                    rowState !== AccountState.RUNNING && "bg-sidebar",
                  )
                : "ml-auto flex items-center gap-1"}
            >
              <AccountStateIcon account={a} />
              <!-- ! Rail mode has no room for a second icon beside the state one: its own
                   tooltip (`named`) already names it. -->
              {#if a.duplicate_elsewhere && !rail}
                <Tip text={t.account_elsewhere_rail_label()}>
                  {#snippet children(props)}
                    <span
                      {...props}
                      role="img"
                      aria-label={t.account_elsewhere_rail_label()}
                      tabindex="-1"
                      class="inline-flex shrink-0 cursor-help text-warning-emphasis"
                    >
                      <Icon name={IconName.ALERT} size={14} />
                    </span>
                  {/snippet}
                </Tip>
              {/if}
            </span>
          {/snippet}
          {#snippet accountBody(props: TriggerPropsType)}
            <button
              {...props}
              class={cn(
                itemClass(false, false),
                "isolate overflow-hidden font-semibold text-sidebar-foreground",
                !rail && "pl-8",
              )}
              type="button"
              data-account-row={a.id}
              onclick={() => openAccount(a.id)}
            >
              {@render accountContent()}
            </button>
          {/snippet}
          <div class="relative flex flex-col gap-0.5">
            {@render named(
              a.duplicate_elsewhere
                ? t.account_elsewhere_rail_tip({ account: strong(accountName(a)) })
                : escapeEmphasis(accountName(a)),
              accountBody,
            )}
            {#if !rail}
              <button
                type="button"
                class="absolute top-1.5 left-1 z-10 flex size-6 items-center justify-center rounded-sm text-muted-foreground transition-colors hover:bg-sidebar-accent hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/50 focus-visible:outline-none"
                aria-label={selected
                  ? t.nav_account_collapse({ account: accountName(a) })
                  : t.nav_account_expand({ account: accountName(a) })}
                aria-expanded={selected}
                data-account-chevron={a.id}
                onclick={() => (opened = selected ? null : a.id)}
              >
                <Icon
                  name={IconName.RIGHT}
                  size={16}
                  class={cn("transition-transform", selected && "rotate-90")}
                />
              </button>
            {/if}
            {#if selected}
              <div
                class={cn(
                  "mt-0.5 mb-1.5 flex flex-col gap-0.5",
                  rail
                    ? "rounded-md bg-sidebar-accent/40 py-0.5"
                    : "ml-5.5 border-l border-input pl-2.5",
                )}
              >
                {#each sub as item (item.page)}
                  {#snippet subBody(props: TriggerPropsType)}
                    {@const current = app.page === item.page && app.selectedAccount === a.id}
                    <button
                      {...props}
                      class={itemClass(current, true)}
                      type="button"
                      aria-current={current ? "page" : undefined}
                      onclick={() => navigate(item.page, a.id)}
                    >
                      <span class="box-content flex h-lh shrink-0 items-center py-1 leading-tight">
                        <Icon name={PAGE_ICONS[item.page]} size={16} />
                      </span><span
                        class={rail ? "sr-only" : "min-w-0 py-1 leading-tight break-words"}
                      >
                        {item.label}
                      </span>
                      {#if BETA_PAGES.has(item.page) && !rail}<span class="flex self-center">
                          <BetaBadge />
                        </span>{/if}
                    </button>
                  {/snippet}
                  {@render named(railName(item), subBody)}
                {/each}
              </div>
            {/if}
          </div>
        {/each}
      </div>
    </div>
  </div>
  <div class={cn("pt-1.5 pb-2", rail ? "flex justify-center px-2" : "px-2.5")}>
    {#if rail}
      <IconButton
        icon={IconName.PLUS}
        label={t.accounts_add()}
        busy={false}
        disabled={!app.snapshot?.vault.unlocked}
        variant={ButtonVariant.OUTLINE}
        size={ButtonSize.MD}
        onclick={() => (app.loginDialog = true)}
      />
    {:else}
      <TextButton
        label={t.accounts_add()}
        icon={IconName.PLUS}
        variant={ButtonVariant.OUTLINE}
        size={ButtonSize.MD}
        type={ButtonType.BUTTON}
        disabled={!app.snapshot?.vault.unlocked}
        class="w-full"
        onclick={() => {
          app.navDrawer = false;
          app.loginDialog = true;
        }}
      />
    {/if}
  </div>
  <div class="flex items-center gap-2 text-xs text-muted-foreground tabular-nums">
    <span class="h-px flex-1 bg-border"></span>
    <TextLink
      text={`v${app.snapshot?.version ?? app.info?.version ?? ""}`}
      target={{ url: REPO_URL, mark: LinkMark.END }}
      size={LinkSize.SM}
      tone={LinkTone.MUTED}
      rest={LinkRest.PLAIN}
    />
    <span class="h-px flex-1 bg-border"></span>
  </div>
  <div class={cn("flex flex-col gap-2.5 pt-2 pb-3", rail ? "items-center px-2" : "px-3")}>
    {#if controls}<div class="flex items-center gap-2">{@render controls()}</div>{/if}
    {#if rail}
      <IconButton
        icon={IconName.ALERT}
        label={t.nav_feedback()}
        busy={false}
        disabled={false}
        variant={ButtonVariant.OUTLINE}
        size={ButtonSize.MD}
        onclick={() => (app.feedbackDialog = true)}
      />
    {:else}
      <TextButton
        label={t.nav_feedback()}
        icon={IconName.ALERT}
        variant={ButtonVariant.OUTLINE}
        size={ButtonSize.MD}
        type={ButtonType.BUTTON}
        disabled={false}
        class="h-auto min-h-8 w-full items-start justify-start py-1.5 text-left leading-snug whitespace-normal [&>svg]:my-[calc((1lh-1rem)/2)]"
        onclick={() => {
          app.navDrawer = false;
          app.feedbackDialog = true;
        }}
      />
      <PoweredBy />
    {/if}
  </div>
</nav>

<style>
  /* ! The account's state as a light behind the row's right end, in its colour (`currentColor`):
     above the row's hover fill, under its text. Only a running account's moves, by opacity and
     transform, each row out of step with the next. */
  .account-aura {
    --aura: 20%;
    position: absolute;
    inset-block: 0;
    right: 0;
    z-index: -1;
    width: 58%;
    pointer-events: none;
    background: linear-gradient(
      to left,
      color-mix(in oklab, currentColor var(--aura), transparent),
      color-mix(in oklab, currentColor calc(var(--aura) * 0.4), transparent) 45%,
      transparent
    );
  }

  :global(:root[data-theme="LIGHT"]) .account-aura {
    --aura: 18%;
  }

  .account-aura[data-rail] {
    width: 100%;
  }

  .account-aura > span {
    display: none;
  }

  .account-aura[data-running] {
    animation: account-aura-breathe 3.6s cubic-bezier(0.45, 0, 0.55, 1) infinite alternate;
    animation-delay: calc(var(--row) * -1.1s);
  }

  .account-aura[data-running] > span {
    display: block;
    position: absolute;
    inset-block: 0;
    right: 0;
    width: 55%;
    background: linear-gradient(
      to left,
      transparent,
      color-mix(in oklab, currentColor 34%, transparent) 45%,
      transparent
    );
    opacity: 0;
    animation: account-aura-sheen 3.4s cubic-bezier(0.45, 0, 0.55, 1) infinite;
    animation-delay: calc(var(--row) * -1.3s);
  }

  @keyframes account-aura-breathe {
    from {
      opacity: 0.4;
    }
    to {
      opacity: 1;
    }
  }

  @keyframes account-aura-sheen {
    0% {
      transform: translateX(60%);
      opacity: 0;
    }
    15% {
      opacity: 1;
    }
    60%,
    100% {
      transform: translateX(-75%);
      opacity: 0;
    }
  }
</style>
