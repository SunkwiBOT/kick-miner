<script lang="ts">
  import { TIMELINE_VIEW_PARAM, type TimelineView } from "../../lib/catalogue/timeline.constants";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { showTab } from "../../lib/state/router";
  import Segmented from "../ui/Segmented.svelte";
  import { viewOptions } from "./catalogue.utils";

  // ! A campaign or badge list's Calendar / Cards switch, at the end of its filter row.
  type ViewTogglePropsType = { view: TimelineView };

  let { view }: ViewTogglePropsType = $props();
</script>

<span class="ml-auto" data-view-toggle>
  <Segmented
    value={view}
    options={viewOptions()}
    label={t.catalogue_view()}
    onchange={(next) => showTab(TIMELINE_VIEW_PARAM, next)}
  />
</span>
