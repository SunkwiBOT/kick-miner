<script lang="ts">
  import type { Snippet } from "svelte";

  import { farmsNothing } from "../../lib/accounts/farm-switches";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import { t } from "../../lib/i18n/i18n.svelte";
  import Avatar from "./Avatar.svelte";
  import AccountStatusBadges from "./AccountStatusBadges.svelte";
  import { AvatarSize } from "./picture.constants";

  // ! Without a `subtitle`, the line under the name only says an account whose switches are all off
  // farms nothing; what the others farm, their status badges already say.
  type AccountHeadingPropsType = {
    account: AccountSnapshotType;
    subtitle?: string;
    actions?: Snippet;
    // ! After the name's badges: the « ? » of a tip closed for this account (`DismissibleNotice`).
    help?: Snippet;
  };

  let { account, subtitle, actions, help }: AccountHeadingPropsType = $props();

  const idle = $derived(farmsNothing(account.settings));
</script>

<div class="flex flex-wrap items-center gap-x-3 gap-y-2.5">
  <Avatar url={account.avatar_url} name={account.display_name} size={AvatarSize.LG} />
  <!-- ! The name alone on its line, its badges always on the next: never beside the name on some
       rows and under it on others. -->
  <div class="flex min-w-0 flex-[1_1_12rem] flex-col gap-1">
    <span class="truncate text-base font-semibold" data-account-name>{account.display_name}</span>
    <span class="flex min-w-0 flex-wrap items-center gap-2" data-account-badges>
      <AccountStatusBadges {account} />
      {@render help?.()}
    </span>
    {#if subtitle}
      <span class="text-hint text-muted-foreground">{subtitle}</span>
    {:else if idle}
      <span class="text-hint text-warning-emphasis" data-farmed-nothing>
        {t.overview_nothing_title()}
      </span>
    {/if}
  </div>
  {#if actions}<div class="flex max-w-full shrink-0 flex-wrap items-center gap-2">
      {@render actions()}
    </div>{/if}
</div>
