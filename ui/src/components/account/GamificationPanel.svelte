<script lang="ts">
  import GamificationCard from "./GamificationCard.svelte";
  import Panel from "../ui/Panel.svelte";
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import { t } from "../../lib/i18n/i18n.svelte";

  type GamificationPanelPropsType = { account: AccountSnapshotType };

  let { account }: GamificationPanelPropsType = $props();
</script>

<Panel title={t.gamification_title()}>
  <GamificationCard gamification={account.gamification} />
</Panel>
