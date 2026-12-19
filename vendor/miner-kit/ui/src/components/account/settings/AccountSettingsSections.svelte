<script lang="ts">
  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import { sectionSpy } from "../../../lib/state/section-spy.svelte";
  import PageBody from "../../ui/PageBody.svelte";
  import SettingsLayout from "../../settings/SettingsLayout.svelte";
  import { Page } from "../../../lib/state/state.constants";
  import AccountSaveBar from "../AccountSaveBar.svelte";
  import type { AccountSettingsSectionType } from "./account-settings.types";

  type AccountSettingsSectionsPropsType = {
    account: AccountSnapshotType;
    sections: AccountSettingsSectionType[];
  };

  let { account, sections }: AccountSettingsSectionsPropsType = $props();

  let shown = $state<string>("");
</script>

<!-- ! One page in sections, the summary beside them following the scroll; the section shown goes
     in the address as its hash. -->
<PageBody>
  <SettingsLayout
    entries={sections.map((section) => ({
      key: section.key,
      label: section.label,
      icon: section.icon,
      danger: section.danger,
    }))}
    shown={shown || sections[0]?.key || ""}
    readable={true}
  >
    <div
      class="flex min-w-0 flex-col gap-5"
      data-panel-layout
      {@attach sectionSpy((section) => (shown = section))}
    >
      {#each sections as section (section.key)}
        <div id={section.key} class="flex scroll-mt-4 flex-col gap-5" data-section={section.key}>
          {@render section.body()}
        </div>
      {/each}
    </div>
  </SettingsLayout>
  <AccountSaveBar {account} page={Page.ACCOUNT_SETTINGS} />
</PageBody>
