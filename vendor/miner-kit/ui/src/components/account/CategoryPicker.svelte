<script lang="ts">
  import type { CategoryEntryType } from "../../lib/bindings/CategoryEntryType";
  import type { SearchResponseType } from "../../lib/bindings/SearchResponseType";
  import { runningCategories } from "../../lib/catalogue/categories.utils";
  import { BoxArtSize } from "../../lib/format.constants";
  import { boxArt, number } from "../../lib/format.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { matchesSearch, normalizeSearch } from "../../lib/search/search.utils";
  import { coreLimits } from "../../lib/state/limits";
  import { ticker } from "../../lib/state/ticker.svelte";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import { accountPerson, strong } from "../../lib/text.utils";
  import AddPicker from "../ui/AddPicker.svelte";
  import Thumb from "../ui/Thumb.svelte";
  import { PictureKind, ThumbSize } from "../ui/picture.constants";

  // ! `description` names the account, as its first person.
  type CategoryPickerPropsType = {
    open?: boolean;
    account: AccountSnapshotType;
    description: string;
    taken: readonly CategoryEntryType[];
    onpick: (category: CategoryEntryType) => void;
  };

  type OfferType = { entry: CategoryEntryType; drops: number };

  let {
    open = $bindable(false),
    account,
    description,
    taken,
    onpick,
  }: CategoryPickerPropsType = $props();

  const running = $derived(runningCategories(ticker.now));

  const isTaken = (offer: OfferType): boolean =>
    taken.some((known) => known.name.toLowerCase() === offer.entry.name.toLowerCase());

  // ! Only real categories: the running ones first, then the platform's answer, one per name.
  const offers = (query: string, found: SearchResponseType): OfferType[] => {
    if (query.trim().length < coreLimits().search_min_chars) {
      return [];
    }

    const needle = normalizeSearch(query);
    const out = new Map<string, OfferType>();
    const dropsOf = (name: string): number =>
      running.find(({ category }) => category.name.toLowerCase() === name.toLowerCase())?.drops ??
      0;

    for (const { category, drops } of running.filter(({ category }) =>
      matchesSearch(category.name, needle),
    )) {
      out.set(category.name.toLowerCase(), {
        entry: { id: category.id, name: category.name, box_art_url: category.box_art_url },
        drops,
      });
    }

    for (const category of found.categories) {
      const key = category.name.toLowerCase();

      if (!out.has(key)) {
        out.set(key, {
          entry: { id: category.id, name: category.name, box_art_url: category.box_art_url },
          drops: dropsOf(category.name),
        });
      }
    }

    return [...out.values()];
  };
</script>

{#snippet lead(offer: OfferType)}
  <Thumb
    src={boxArt(offer.entry.box_art_url, BoxArtSize.ROW)}
    kind={PictureKind.GAME}
    size={ThumbSize.MD}
    fallback={{ name: offer.entry.name }}
  />
{/snippet}

<AddPicker
  label={t.drops_add_category()}
  bind:open
  placeholder={t.drops_add_category_placeholder()}
  {description}
  people={[accountPerson(account)]}
  remote={true}
  {offers}
  key={(offer) => offer.entry.name.toLowerCase()}
  name={(offer) => offer.entry.name}
  taken={isTaken}
  details={(offer) =>
    offer.drops
      ? [
          t.category_drops_available({
            count: offer.drops,
            formattedCount: strong(number(offer.drops)),
          }),
        ]
      : []}
  {lead}
  onpick={(offer) => onpick(offer.entry)}
/>
