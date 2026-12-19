<script lang="ts">
  import { t } from "../../lib/i18n/i18n.svelte";
  import { BadgeMeaning } from "../../lib/badge-meanings.constants";
  import Badge from "./Badge.svelte";
</script>

<Badge text={t.common_beta()} meaning={BadgeMeaning.BETA} />
