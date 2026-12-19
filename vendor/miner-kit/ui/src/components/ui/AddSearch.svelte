<script lang="ts" generics="T">
  import type { Snippet } from "svelte";

  import type { SearchResponseType } from "../../lib/bindings/SearchResponseType";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { SEARCH_ROW_ESTIMATE_PX } from "../../lib/search/search.constants";
  import { PlatformSearch } from "../../lib/search/search.svelte";
  import type { TextPersonType } from "../../lib/text.utils";
  import ListRow from "./ListRow.svelte";
  import RichText from "./RichText.svelte";
  import SearchField from "./SearchField.svelte";
  import SearchNoResult from "./SearchNoResult.svelte";
  import TextButton from "./TextButton.svelte";
  import VirtualList from "./VirtualList.svelte";
  import { ListSize } from "./virtual-list.constants";
  import { ButtonSize, ButtonType, ButtonVariant } from "./button.constants";
  import { edgeFade, overscrollWhenScrollable } from "./edge-fade.utils";

  // ! `offers`: what the typed text offers, given the platform's answer when `remote`. Only the
  // results box scrolls: the field above it stays in view however long the list. `description`
  // names where the offer goes, its accounts drawn from `people`.
  type AddSearchPropsType = {
    placeholder: string;
    description?: string;
    people?: TextPersonType[];
    remote: boolean;
    offers: (query: string, found: SearchResponseType) => T[];
    key: (offer: T) => string;
    name: (offer: T) => string;
    taken: (offer: T) => boolean;
    details: (offer: T) => string[];
    lead?: Snippet<[T]>;
    badges?: Snippet<[T]>;
    onpick: (offer: T) => void;
  };

  let {
    placeholder,
    description,
    people = [],
    remote,
    offers,
    key,
    name,
    taken,
    details,
    lead,
    badges,
    onpick,
  }: AddSearchPropsType = $props();

  let query = $state("");
  const finder = new PlatformSearch();

  const shown = $derived(offers(query, finder.results));

  const pick = (offer: T): void => {
    if (!taken(offer)) {
      onpick(offer);
    }
  };

  // ! Enter picks the first offer still free, never the typed text itself.
  const submit = (event: SubmitEvent): void => {
    event.preventDefault();
    const first = shown.find((offer) => !taken(offer));

    if (first) {
      pick(first);
    } else if (remote) {
      finder.now(query);
    }
  };
</script>

<form class="flex min-h-0 flex-col gap-2" onsubmit={submit} data-add-search>
  {#if description}<p class="text-hint text-muted-foreground" data-add-description>
      <RichText text={description} {people} />
    </p>{/if}
  <SearchField
    {placeholder}
    aria-label={placeholder}
    bind:value={query}
    busy={remote && finder.busy}
    oninput={() => {
      if (remote) {
        finder.update(query);
      }
    }}
  />
  {#if shown.length > 0}
    <div
      class="min-h-0 shrink overflow-y-auto rounded-lg border"
      role="list"
      aria-label={placeholder}
      data-add-results
      {@attach edgeFade}
      {@attach overscrollWhenScrollable}
    >
      <!-- ! The results' own box above scrolls them: the list stands whole inside it. -->
      <VirtualList items={shown} {key} estimate={SEARCH_ROW_ESTIMATE_PX} size={ListSize.WHOLE}>
        {#snippet item(offer)}
          {@const already = taken(offer)}
          {#snippet offerLead()}{@render lead?.(offer)}{/snippet}
          {#snippet offerBadges()}{@render badges?.(offer)}{/snippet}
          <!-- ! A row already there keeps its full contrast: its detail says so, and it offers no choice. -->
          <ListRow
            title={name(offer)}
            details={[...details(offer), already ? t.import_entry_already() : ""].filter(Boolean)}
            onopen={already ? undefined : () => pick(offer)}
            muted={false}
            lead={lead ? offerLead : undefined}
            badges={badges ? offerBadges : undefined}
          >
            {#snippet trailing()}
              {#if !already}
                <TextButton
                  label={t.search_pick()}
                  icon={IconName.PLUS}
                  variant={ButtonVariant.OUTLINE}
                  size={ButtonSize.SM}
                  type={ButtonType.BUTTON}
                  disabled={false}
                  onclick={() => pick(offer)}
                />
              {/if}
            {/snippet}
          </ListRow>
        {/snippet}
      </VirtualList>
    </div>
  {/if}
  <SearchNoResult shown={remote && shown.length === 0 && finder.answered} {query} />
</form>
