<script lang="ts">
  import type { StreamerPointsType } from "../../lib/bindings/StreamerPointsType";
  import { knownChannels } from "../../lib/channels/channels.svelte";
  import { number } from "../../lib/format.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { ButtonSize, ButtonVariant } from "../ui/button.constants";
  import ChannelLink from "../ui/ChannelLink.svelte";
  import IconButton from "../ui/IconButton.svelte";
  import PointsAmount from "../ui/PointsAmount.svelte";

  type TopStreamersListPropsType = {
    rows: StreamerPointsType[];
    ariaLabel: string;
    emptyText: string;
    onopencurve: (login: string) => void;
  };

  let { rows, ariaLabel, emptyText, onopencurve }: TopStreamersListPropsType = $props();
</script>

{#if rows.length === 0}
  <p class="text-hint text-muted-foreground">{emptyText}</p>
{:else}
  <ul class="flex flex-col divide-y" aria-label={ariaLabel}>
    {#each rows as row (row.login)}
      {@const channel = knownChannels[row.login]}
      <li class="flex items-center justify-between gap-3 py-2.5">
        <ChannelLink
          login={row.login}
          name={channel?.display_name ?? row.login}
          avatar={channel?.avatar_url}
        />
        <span class="flex shrink-0 items-center gap-1.5">
          <PointsAmount text={number(row.points)} login={row.login} />
          <IconButton
            icon={IconName.CHART}
            label={t.stats_curve_open({ streamer: channel?.display_name ?? row.login })}
            tooltip={t.stats_curve_open_tip()}
            busy={false}
            disabled={false}
            variant={ButtonVariant.GHOST}
            size={ButtonSize.SM}
            onclick={() => onopencurve(row.login)}
          />
        </span>
      </li>
    {/each}
  </ul>
{/if}
