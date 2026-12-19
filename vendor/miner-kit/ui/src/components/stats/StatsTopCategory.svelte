<script lang="ts">
  import type { DropsByCategoryType } from "../../lib/bindings/DropsByCategoryType";
  import { categoryArt, categoryPageUrl } from "../../lib/catalogue/categories.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import CategoryName from "../ui/CategoryName.svelte";
  import { ThumbSize } from "../ui/picture.constants";

  type StatsTopCategoryPropsType = { topCategory: DropsByCategoryType | undefined };

  let { topCategory }: StatsTopCategoryPropsType = $props();
</script>

{#if !topCategory}
  <span class="min-w-0 truncate text-muted-foreground">{t.stats_tile_top_empty()}</span>
{:else if topCategory.category}
  <CategoryName
    name={topCategory.category}
    url={categoryPageUrl(topCategory.category, undefined)}
    art={categoryArt(topCategory.category, undefined)}
    size={ThumbSize.XS}
  />
{:else}
  <span class="min-w-0 truncate text-muted-foreground">{t.stats_category_unknown()}</span>
{/if}
