<script lang="ts">
  import { ownedByAny, searchesChannel } from "../../../lib/accounts/own-channel";
  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import type { ChannelType } from "../../../lib/bindings/ChannelType";
  import type { SearchResponseType } from "../../../lib/bindings/SearchResponseType";
  import type { SearchChannelType } from "../../../lib/bindings/SearchChannelType";
  import { searchedChannel } from "../../../lib/channels/channels.svelte";
  import { t } from "../../../lib/i18n/i18n.svelte";
  import { channelVerified } from "../../../platform/search";
  import AddSearch from "../../ui/AddSearch.svelte";
  import ChannelAvatar from "../../ui/ChannelAvatar.svelte";
  import VerifiedBadge from "../../ui/VerifiedBadge.svelte";
  import { AvatarSize } from "../../ui/picture.constants";

  type SearchImportPropsType = {
    open: boolean;
    owners: AccountSnapshotType[];
    existing: string[];
    onadd: (logins: string[], channels: ChannelType[]) => void;
  };

  let { open, owners, existing, onadd }: SearchImportPropsType = $props();

  // ! An account's own channel is found only by its exact name, and then shown refused.
  const offers = (query: string, found: SearchResponseType): SearchChannelType[] =>
    found.channels.filter(
      (channel) => !ownedByAny(owners, channel.id) || searchesChannel(query, channel),
    );
</script>

{#snippet lead(found: SearchChannelType)}
  <ChannelAvatar
    url={found.avatar_url}
    name={found.display_name}
    size={AvatarSize.MD}
    live={found.live}
  />
{/snippet}

{#snippet badges(found: SearchChannelType)}
  {#if channelVerified(found)}<VerifiedBadge />{/if}
{/snippet}

{#if open}
  <AddSearch
    placeholder={t.account_points_add_placeholder()}
    remote={true}
    {offers}
    key={(found) => found.login}
    name={(found) => found.display_name}
    taken={(found) => existing.includes(found.login)}
    refused={(found) => (ownedByAny(owners, found.id) ? t.own_channel_reason() : null)}
    details={() => []}
    {lead}
    {badges}
    onpick={(found) => onadd([found.login], [searchedChannel(found)])}
  />
{/if}
