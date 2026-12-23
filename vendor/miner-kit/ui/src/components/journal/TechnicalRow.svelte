<script lang="ts">
  import { accountName } from "../../lib/accounts/account-name";
  import { TableCell, TableRow } from "$lib/components/ui/table";
  import { cn } from "$lib/utils";
  import Value from "../ui/Value.svelte";
  import { INLINE_PICTURE_GAP_CLASSES } from "../ui/ui.constants";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import { elapsed, number } from "../../lib/format.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { JournalEntryKind, LEVEL_MEANINGS } from "../../lib/journal/journal.constants";
  import {
    LEVEL_LABELS,
    type JournalEntryType,
    type JournalRequestType,
  } from "../../lib/journal/journal.utils";
  import { GROUP_COUNT_PREFIX, TIME_RANGE_SEPARATOR } from "../../lib/requests/requests.constants";
  import {
    REQUEST_KIND_LABELS,
    resultHint,
    resultText,
    SOCKET_EVENT_LABELS,
    targetParts,
  } from "../../lib/requests/requests.utils";
  import { app } from "../../lib/state/app.svelte";
  import { nameText, strong } from "../../lib/text.utils";
  import {
    formatClock,
    formatClockWithSeconds,
    formatDate,
    formatShortDateTimeWithSeconds,
  } from "../../lib/time/time.utils";
  import { LogLevel } from "../../lib/bindings/LogLevel";
  import Avatar from "../ui/Avatar.svelte";
  import Badge from "../ui/Badge.svelte";
  import EmptyValue from "../ui/EmptyValue.svelte";
  import Part from "../ui/Part.svelte";
  import Parts from "../ui/Parts.svelte";
  import RichText from "../ui/RichText.svelte";
  import Tip from "../ui/Tip.svelte";
  import { AvatarSize } from "../ui/picture.constants";
  import { BadgeMeaning } from "../../lib/badge-meanings.constants";

  type TechnicalEntryType = Exclude<JournalEntryType, { kind: JournalEntryKind.EVENT }>;

  type TechnicalRowPropsType = {
    entry: TechnicalEntryType;
    showAccount: boolean;
    wide: boolean;
  };

  let { entry, showAccount, wide }: TechnicalRowPropsType = $props();

  const accounts = $derived(app.snapshot?.accounts ?? []);

  const owner = $derived.by((): AccountSnapshotType | undefined => {
    if (entry.kind === JournalEntryKind.LINE) {
      const login = entry.line.account?.toLowerCase();

      return login ? accounts.find((account) => account.login === login) : undefined;
    }

    const id = entry.request.account_id;

    return id ? accounts.find((account) => account.id === id) : undefined;
  });

  const shownAccount = $derived(
    (owner ? accountName(owner) : undefined) ??
      (entry.kind === JournalEntryKind.LINE ? entry.line.account : entry.request.account_id),
  );

  const badge = $derived(
    entry.kind === JournalEntryKind.LINE
      ? { text: LEVEL_LABELS[entry.level]?.() ?? entry.level, icon: IconName.FILE }
      : { text: REQUEST_KIND_LABELS[entry.request.kind](), icon: IconName.GLOBE },
  );
</script>

{#snippet time()}
  {#if entry.kind === JournalEntryKind.REQUEST && entry.request.group}
    <time datetime={entry.at}>
      <Value text={formatShortDateTimeWithSeconds(entry.at)} />
    </time>{TIME_RANGE_SEPARATOR}<time datetime={entry.request.group.until}>
      <Value text={formatClock(entry.request.group.until)} />
    </time>
  {:else}
    <time datetime={entry.at}><Value text={formatShortDateTimeWithSeconds(entry.at)} /></time>
  {/if}
{/snippet}

{#snippet account(cell: boolean)}
  <Tip text={nameText(shownAccount ?? "")} whenCut={true}>
    {#snippet children(props)}
      <span
        {...props}
        tabindex="-1"
        class={cn(
          "inline-flex items-center align-middle whitespace-nowrap",
          // ! In a table cell the name keeps its width, the line's column giving way; in a card it may be cut.
          cell ? "min-w-max" : "max-w-full",
          INLINE_PICTURE_GAP_CLASSES,
        )}
      >
        <Avatar url={owner?.avatar_url} name={shownAccount ?? ""} size={AvatarSize.XS} />
        <span class="truncate font-semibold">{shownAccount}</span>
      </span>
    {/snippet}
  </Tip>
{/snippet}

{#snippet request(request: JournalRequestType)}
  {@const failed = entry.level === LogLevel.ERROR}
  {@const hint = resultHint(request)}
  <Parts>
    {#if request.method}<Part class="font-semibold" data-request-method>
        {request.method}
      </Part>{/if}<Part
      class={cn(
        "whitespace-nowrap font-semibold",
        failed ? "text-destructive" : "text-success-foreground",
      )}
    >
      {#if hint}
        <Tip text={hint}>
          {#snippet children(props)}
            <span {...props} class="cursor-help underline decoration-dotted underline-offset-2">
              {resultText(request)}
            </span>
          {/snippet}
        </Tip>
        <span class="sr-only">{hint}</span>
      {:else}
        {resultText(request)}
      {/if}
    </Part><Part class="whitespace-nowrap text-muted-foreground">
      <Value text={elapsed(request.duration_ms)} />
    </Part>{#if request.group}<Part class="whitespace-nowrap text-muted-foreground">
        <RichText text={t.requests_max({ duration: strong(elapsed(request.group.max_ms)) })} />
      </Part>{/if}{#if request.target}<Part>
        {#each targetParts(request.target) as part, index (index)}{#if index > 0}<wbr
            />{/if}{part}{/each}
      </Part>{/if}{#if request.socket}<Part class="text-muted-foreground">
        {SOCKET_EVENT_LABELS[request.socket]()}
      </Part>{/if}{#if request.group}
      {@const groupHint = t.requests_group_hint({
        count: request.group.count,
        formattedCount: strong(number(request.group.count)),
        from: strong(formatClock(request.at)),
        to: strong(formatClock(request.group.until)),
      })}
      <Part>
        <Badge
          text={strong(`${GROUP_COUNT_PREFIX}${number(request.group.count)}`)}
          meaning={BadgeMeaning.COUNT}
          hint={groupHint}
        />
        <span class="sr-only"><RichText text={groupHint} /></span>
      </Part>
    {/if}
  </Parts>
  {#if request.detail}
    <samp class="block text-muted-foreground">{request.detail}</samp>
  {/if}
{/snippet}

{#snippet text()}
  <span class="font-mono text-xs leading-normal break-words" data-technical={entry.kind}>
    {#if entry.kind === JournalEntryKind.LINE}
      <samp
        class={cn(
          "whitespace-pre-wrap",
          entry.level === LogLevel.ERROR && "text-destructive",
          entry.level === LogLevel.WARN && "text-warning-foreground",
        )}
      >
        {entry.line.text}
      </samp>
    {:else}
      {@render request(entry.request)}
    {/if}
  </span>
{/snippet}

{#snippet kindBadge()}
  <Badge text={badge.text} meaning={LEVEL_MEANINGS[entry.level]} icon={badge.icon} />
{/snippet}

{#if wide}
  <TableRow>
    <TableCell class="pl-0 text-xs text-muted-foreground tabular-nums">
      <span class="flex flex-col">
        <Value text={formatDate(entry.at, true)} />
        {#if entry.kind === JournalEntryKind.REQUEST && entry.request.group}<span>
            <time datetime={entry.at}>
              <Value text={formatClockWithSeconds(entry.at)} />
            </time>{TIME_RANGE_SEPARATOR}<time datetime={entry.request.group.until}>
              <Value text={formatClock(entry.request.group.until)} />
            </time>
          </span>{:else}<time datetime={entry.at}>
            <Value text={formatClockWithSeconds(entry.at)} />
          </time>{/if}
      </span>
    </TableCell>
    {#if showAccount}
      <TableCell>
        {#if shownAccount}{@render account(true)}{:else}<EmptyValue />{/if}
      </TableCell>
    {/if}
    <TableCell class="max-w-0 whitespace-normal">{@render text()}</TableCell>
    <TableCell>{@render kindBadge()}</TableCell>
  </TableRow>
{:else}
  <li class="flex flex-col gap-1 py-3">
    {@render text()}
    <Parts class="text-xs leading-relaxed text-muted-foreground">
      <Part class="tabular-nums">{@render time()}</Part>{#if showAccount && shownAccount}<Part>
          {@render account(false)}
        </Part>{/if}
    </Parts>
    <span class="flex flex-wrap items-center gap-1.5">{@render kindBadge()}</span>
  </li>
{/if}
