<script lang="ts">
  import type { Snippet } from "svelte";

  import type { AccountSettingsType } from "../../lib/bindings/AccountSettingsType";
  import type { NoticeKey } from "../../lib/bindings/NoticeKey";
  import { dismissNotice, noticeDismissed } from "../../lib/notices/notices.svelte";
  import type { TextCategoryType, TextLinkType, TextPersonType } from "../../lib/text.utils";
  import Notice from "./Notice.svelte";
  import NoticeHelp from "./NoticeHelp.svelte";
  import type { NoticeTone } from "./ui.constants";

  // ! A tip or suggestion its accounts' user may close: shown with its × until closed for every
  // account it names, then never again for them, whatever brings its reason back. The host renders
  // it twice with the same props: where it stands, and with `help` where its « ? » goes once it is
  // closed (its module's header), that « ? » opening the same notice.
  type DismissibleNoticePropsType = {
    accounts: { id: string; settings: AccountSettingsType }[];
    notice: NoticeKey;
    tone: NoticeTone;
    // ! The « ? »'s name: the notice's title when it has one.
    label: string;
    title?: string;
    text?: string;
    body?: Snippet;
    links?: TextLinkType[];
    categories?: TextCategoryType[];
    people?: TextPersonType[];
    actions?: Snippet;
    help?: boolean;
  };

  let {
    accounts,
    notice,
    tone,
    label,
    title,
    text,
    body,
    links,
    categories,
    people,
    actions,
    help = false,
  }: DismissibleNoticePropsType = $props();

  const dismissed = $derived(
    accounts.length > 0 && accounts.every((account) => noticeDismissed(account, notice)),
  );
</script>

{#snippet shown(onclose?: () => void)}
  <Notice {tone} {title} {text} {body} {links} {categories} {people} {actions} {onclose} />
{/snippet}

{#snippet again()}{@render shown()}{/snippet}

{#if help}
  {#if dismissed}<NoticeHelp {tone} {label} content={again} />{/if}
{:else if !dismissed && accounts.length > 0}
  <div class="w-full" data-dismissible-notice={notice}>
    {@render shown(() => dismissNotice(accounts, notice))}
  </div>
{/if}
