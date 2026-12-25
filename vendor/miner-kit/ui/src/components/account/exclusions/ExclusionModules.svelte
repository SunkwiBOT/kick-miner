<script lang="ts">
  import { cn } from "$lib/utils";
  import { editExclusion } from "../../../lib/accounts/exclusion-edits";
  import {
    exclusionName,
    exclusionRows,
    type ExclusionRowType,
  } from "../../../lib/accounts/exclusion-rows";
  import {
    EXCLUSION_MODULES,
    EXCLUSION_SIDES,
    exclusionModule,
    liveSides,
  } from "../../../lib/accounts/exclusions.utils";
  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import type { CategoryEntryType } from "../../../lib/bindings/CategoryEntryType";
  import { ExclusionList } from "../../../lib/bindings/ExclusionList";
  import type { ExclusionSide } from "../../../lib/bindings/ExclusionSide";
  import {
    categoryArt,
    categoryPageUrl,
    sameCategory,
  } from "../../../lib/catalogue/categories.utils";
  import { shownName, t } from "../../../lib/i18n/i18n.svelte";
  import { IconName } from "../../../lib/icons.constants";
  import { coreLimits } from "../../../lib/state/limits";
  import { accountPerson, personMarker, strong } from "../../../lib/text.utils";
  import { BadgeMeaning } from "../../../lib/badge-meanings.constants";
  import {
    IGNORED_KIND_LABELS,
    PLATFORM_EXCLUSION_SIDES,
    exclusionText,
  } from "../../../platform/exclusions";
  import AddPicker from "../../ui/AddPicker.svelte";
  import Badge from "../../ui/Badge.svelte";
  import CategoryName from "../../ui/CategoryName.svelte";
  import EmptyState from "../../ui/EmptyState.svelte";
  import IconButton from "../../ui/IconButton.svelte";
  import Panel, { type PanelFoldType } from "../../ui/Panel.svelte";
  import PanelGrid, { type PanelGridCellType } from "../../ui/PanelGrid.svelte";
  import RichText from "../../ui/RichText.svelte";
  import Toggle from "../../ui/Toggle.svelte";
  import { ButtonSize, ButtonVariant } from "../../ui/button.constants";
  import { ThumbSize } from "../../ui/picture.constants";
  import { ROW_HOVER_CLASSES, ROW_SURFACE_CLASSES } from "../../ui/ui.constants";
  import ExclusionPicture from "./ExclusionPicture.svelte";
  import CategoryPicker from "../CategoryPicker.svelte";
  import ExclusionRemoveDialog from "./ExclusionRemoveDialog.svelte";
  import VirtualList from "../../ui/VirtualList.svelte";

  // ! A row before it is measured: its name, its game and its sentence beside its picture, its
  // switches under them.
  const EXCLUSION_ROW_ESTIMATE_PX = 112;

  type ExclusionModulesPropsType = {
    account: AccountSnapshotType;
    // ! The page's own sides, turned on for what it adds; none on the account settings page, where
    // every side is equal and an entry added there covers them all.
    focus: readonly ExclusionSide[];
    // ! The page's own modules, first in the same grid as these.
    before?: PanelGridCellType[];
  };

  let { account, focus, before = [] }: ExclusionModulesPropsType = $props();

  const rows = $derived(exclusionRows(account));
  const priority = $derived(account.settings.farm.priority_categories);
  const adding = $derived(focus.length > 0 ? focus : EXCLUSION_SIDES);
  const scope = $derived(focus.length > 0 ? focus.join("-").toLowerCase() : "all");

  let removing = $state<ExclusionRowType | null>(null);

  const moduleCell = (
    list: ExclusionList,
    panel: PanelGridCellType["panel"],
  ): PanelGridCellType => ({
    key: EXCLUSION_MODULES[list],
    wide: false,
    folds: { holds: exclusionModule(list) },
    panel,
  });

  // ! Turning off the last side removes the entry: the same dialog as the bin.
  const toggle = (row: ExclusionRowType, side: ExclusionSide, on: boolean): void => {
    if (!on && liveSides(row.sides).length === 1) {
      removing = row;

      return;
    }

    void editExclusion(account, row.ref, row.name, [side], on);
  };

  // ! Already there when it is on every side this page adds to: adding turns the others on.
  const covered = (list: ExclusionRowType[]): ExclusionRowType[] =>
    list.filter((item) => adding.every((side) => liveSides(item.sides).includes(side)));

  const takenCategories = $derived(
    covered(rows.categories).flatMap((item) =>
      item.ref.list === ExclusionList.CATEGORY ? [item.ref.category] : [],
    ),
  );
  const takenWords = $derived(covered(rows.words).map((item) => exclusionName(item).toLowerCase()));

  const addCategory = (category: CategoryEntryType): void => {
    void editExclusion(
      account,
      { list: ExclusionList.CATEGORY, category },
      category.name,
      adding,
      true,
    );
  };

  const addWord = (word: string): void => {
    void editExclusion(account, { list: ExclusionList.WORD, word }, word, adding, true);
  };

  // ! A word is free text: what is typed is the one offer.
  const wordOffers = (query: string): string[] => {
    const word = query.trim();

    return word.length >= coreLimits().search_min_chars ? [word] : [];
  };

  const alsoPriority = (row: ExclusionRowType): boolean =>
    row.ref.list === ExclusionList.CATEGORY &&
    priority.some(
      (entry) => row.ref.list === ExclusionList.CATEGORY && sameCategory(entry, row.ref.category),
    );
</script>

{#snippet row(item: ExclusionRowType)}
  {@const live = liveSides(item.sides)}
  {@const name = exclusionName(item)}
  <!-- ! Its picture as tall as the row, beside everything else; its badges on the right. -->
  <li
    class={cn(
      ROW_SURFACE_CLASSES,
      ROW_HOVER_CLASSES,
      "grid shrink-0 grid-cols-[auto_minmax(0,1fr)] items-center gap-x-3 gap-y-2 border-b px-3 py-2.5 last:border-b-0",
    )}
    data-exclusion={item.key}
  >
    <span class="row-span-2 self-center"><ExclusionPicture row={item} large={false} /></span>
    <span class="flex min-w-0 flex-wrap items-center gap-x-3 gap-y-1.5">
      <span
        class={cn(
          "flex min-w-0 flex-1 basis-40 flex-col gap-0.5",
          live.length === 0 && "opacity-60",
        )}
      >
        <span class="font-semibold break-words">{shownName(name)}</span>
        {#if item.game}
          <!-- ! What it is for: its game with its picture, then the campaign of an item or badge. -->
          <span
            class="flex min-w-0 flex-wrap items-center gap-x-2 gap-y-1 text-xs text-muted-foreground"
            data-exclusion-game
          >
            <CategoryName
              name={item.game.name}
              url={categoryPageUrl(item.game.name, item.game.slug)}
              art={categoryArt(item.game.name, item.game.box_art_url)}
              size={ThumbSize.XS}
            />
            {#if item.campaign}<span class="min-w-0">{shownName(item.campaign.name)}</span>{/if}
          </span>
        {/if}
        <span class="text-hint text-muted-foreground" data-exclusion-text>
          {exclusionText(item.ref.list, item.kind, item.sides)}
        </span>
      </span>
      <span class="ml-auto flex items-center gap-1.5" data-exclusion-badges>
        <span class="flex flex-wrap items-center justify-end gap-1.5">
          {#if item.kind}
            <Badge text={IGNORED_KIND_LABELS[item.kind]()} meaning={BadgeMeaning.LABEL} />
          {/if}
          {#if alsoPriority(item)}
            <Badge
              text={t.exclusions_also_priority()}
              meaning={BadgeMeaning.ATTENTION}
              icon={IconName.STAR}
              hint={t.exclusions_also_priority_hint()}
            />
          {/if}
        </span>
        <IconButton
          icon={IconName.TRASH}
          label={t.exclusions_remove_label({ name: shownName(name) })}
          busy={false}
          disabled={false}
          variant={ButtonVariant.DANGER_GHOST}
          size={ButtonSize.SM}
          onclick={() => (removing = item)}
        />
      </span>
    </span>
    <div class="flex flex-wrap items-center gap-x-3 gap-y-1.5">
      {#each PLATFORM_EXCLUSION_SIDES as view (view.side)}
        {@const on = live.includes(view.side)}
        {@const id = `side-${scope}-${item.key}-${view.side}`}
        <!-- ! A real switch, its side named beside it. -->
        <span
          class="inline-flex items-center gap-2 pr-2 text-xs font-semibold"
          data-side={view.side}
        >
          <Toggle
            {id}
            checked={on}
            disabled={false}
            label={t.exclusions_side_switch({ side: view.label(), name: shownName(name) })}
            onchange={(next) => toggle(item, view.side, next)}
          />
          <label
            for={id}
            class={cn("cursor-pointer", on ? "text-foreground" : "text-muted-foreground")}
          >
            {view.label()}
          </label>
        </span>
      {/each}
    </div>
  </li>
{/snippet}

{#snippet list(items: ExclusionRowType[], empty: string)}
  {#if items.length === 0}
    <EmptyState text={empty} />
  {:else}
    <VirtualList
      {items}
      key={(item) => item.key}
      estimate={EXCLUSION_ROW_ESTIMATE_PX}
      tag="ul"
      class="m-0 list-none rounded-lg border p-0"
      data-exclusions-list
    >
      {#snippet item(entry)}{@render row(entry)}{/snippet}
    </VirtualList>
  {/if}
{/snippet}

{#snippet ignoredPanel(fold: PanelFoldType | undefined)}
  <Panel
    {fold}
    title={t.exclusions_ignored_title()}
    count={rows.ignored.length}
    description={t.exclusions_ignored_hint({ ignore: strong(t.campaign_ignore()) })}
  >
    <div data-module={EXCLUSION_MODULES[ExclusionList.IGNORED]}>
      {@render list(rows.ignored, t.exclusions_ignored_empty())}
    </div>
  </Panel>
{/snippet}

{#snippet categoriesPanel(fold: PanelFoldType | undefined)}
  <Panel
    {fold}
    title={t.exclusions_categories()}
    count={rows.categories.length}
    description={t.exclusions_categories_hint()}
  >
    {#snippet actions()}
      <CategoryPicker
        {account}
        description={t.exclusions_add_category_text({ account: personMarker(0) })}
        taken={takenCategories}
        onpick={addCategory}
      />
    {/snippet}
    <div data-module={EXCLUSION_MODULES[ExclusionList.CATEGORY]}>
      {@render list(rows.categories, t.exclusions_categories_empty())}
    </div>
  </Panel>
{/snippet}

{#snippet wordsPanel(fold: PanelFoldType | undefined)}
  <Panel
    {fold}
    title={t.exclusions_words()}
    count={rows.words.length}
    description={t.exclusions_words_hint()}
  >
    {#snippet actions()}
      <AddPicker
        label={t.exclusions_add_word()}
        placeholder={t.exclusions_word_field()}
        description={t.exclusions_add_word_text({ account: personMarker(0) })}
        people={[accountPerson(account)]}
        remote={false}
        offers={wordOffers}
        key={(word) => word.toLowerCase()}
        name={(word) => word}
        taken={(word) => takenWords.includes(word.toLowerCase())}
        details={() => []}
        onpick={addWord}
      />
    {/snippet}
    <div data-module={EXCLUSION_MODULES[ExclusionList.WORD]}>
      {@render list(rows.words, t.exclusions_words_empty())}
    </div>
  </Panel>
{/snippet}

<div class="flex flex-col gap-3" data-exclusion-modules={scope}>
  <p class="text-hint text-muted-foreground" data-exclusions-shared>
    <RichText text={t.exclusions_shared()} />
  </p>
  <PanelGrid
    cells={[
      ...before,
      moduleCell(ExclusionList.IGNORED, ignoredPanel),
      moduleCell(ExclusionList.CATEGORY, categoriesPanel),
      moduleCell(ExclusionList.WORD, wordsPanel),
    ]}
  />
</div>

<ExclusionRemoveDialog {account} row={removing} onclose={() => (removing = null)} />
