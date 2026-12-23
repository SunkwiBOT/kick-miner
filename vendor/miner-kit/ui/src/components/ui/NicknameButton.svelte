<script lang="ts">
  import type { AccountSnapshotType } from "../../lib/bindings/AccountSnapshotType";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import IconButton from "./IconButton.svelte";
  import NicknameDialog from "./NicknameDialog.svelte";
  import { ButtonSize, ButtonVariant } from "./button.constants";

  type NicknameButtonPropsType = { account: AccountSnapshotType };

  let { account }: NicknameButtonPropsType = $props();

  let naming = $state(false);
</script>

<IconButton
  icon={IconName.EDIT}
  label={t.nickname_edit()}
  busy={false}
  disabled={false}
  variant={ButtonVariant.GHOST}
  size={ButtonSize.SM}
  popup={true}
  onclick={() => (naming = true)}
/>
<NicknameDialog open={naming} {account} onclose={() => (naming = false)} />
