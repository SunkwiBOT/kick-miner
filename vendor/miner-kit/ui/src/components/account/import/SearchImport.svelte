<script lang="ts">
  import type { ChannelType } from "../../../lib/bindings/ChannelType";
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
    existing: string[];
    onadd: (logins: string[], channels: ChannelType[]) => void;
  };

  let { open, existing, onadd }: SearchImportPropsType = $props();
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
    offers={(_, found) => found.channels}
    key={(found) => found.login}
    name={(found) => found.display_name}
    taken={(found) => existing.includes(found.login)}
    details={() => []}
    {lead}
    {badges}
    onpick={(found) => onadd([found.login], [searchedChannel(found)])}
  />
{/if}
