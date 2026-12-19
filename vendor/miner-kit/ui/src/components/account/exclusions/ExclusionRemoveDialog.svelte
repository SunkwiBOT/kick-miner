<script lang="ts">
  import { editExclusion, sidesText } from "../../../lib/accounts/exclusion-edits";
  import { exclusionName, type ExclusionRowType } from "../../../lib/accounts/exclusion-rows";
  import { liveSides } from "../../../lib/accounts/exclusions.utils";
  import type { AccountSnapshotType } from "../../../lib/bindings/AccountSnapshotType";
  import { ExclusionList } from "../../../lib/bindings/ExclusionList";
  import type { ExclusionSide } from "../../../lib/bindings/ExclusionSide";
  import { number } from "../../../lib/format.utils";
  import { shownName, t } from "../../../lib/i18n/i18n.svelte";
  import { IconName } from "../../../lib/icons.constants";
  import { strong } from "../../../lib/text.utils";
  import { PLATFORM_EXCLUSION_SIDES } from "../../../platform/exclusions";
  import Dialog from "../../ui/Dialog.svelte";
  import RichText from "../../ui/RichText.svelte";
  import TextButton from "../../ui/TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "../../ui/button.constants";
  import ExclusionPicture from "./ExclusionPicture.svelte";

  type ExclusionRemoveDialogPropsType = {
    account: AccountSnapshotType;
    row: ExclusionRowType | null;
    onclose: () => void;
  };

  let { account, row, onclose }: ExclusionRemoveDialogPropsType = $props();

  const TITLES: Record<ExclusionList, () => string> = {
    [ExclusionList.CATEGORY]: () => t.exclusions_remove_title_category(),
    [ExclusionList.WORD]: () => t.exclusions_remove_title_word(),
    [ExclusionList.IGNORED]: () => t.exclusions_remove_title_ignored(),
  };

  const live = $derived(row ? liveSides(row.sides) : []);
  const several = $derived(live.length > 1);
  const name = $derived(row ? strong(exclusionName(row)) : "");

  const text = $derived.by(() => {
    if (!row) {
      return "";
    }

    const sides = sidesText(live);

    if (several) {
      return t.exclusions_remove_several({
        name,
        sides,
        everywhere: strong(t.exclusions_remove_everywhere()),
        count: strong(number(live.length)),
      });
    }

    return row.ref.list === ExclusionList.WORD
      ? t.exclusions_remove_one_word({ name, sides })
      : t.exclusions_remove_one({ name, sides });
  });

  const remove = (sides: readonly ExclusionSide[]): void => {
    if (row) {
      void editExclusion(account, row.ref, row.name, sides, false);
    }

    onclose();
  };
</script>

<Dialog
  open={row !== null}
  title={row ? TITLES[row.ref.list]() : ""}
  wide={several}
  dismissible={true}
  dirty={false}
  busy={false}
  closeLabel={t.common_close()}
  {onclose}
>
  {#if row}
    <div class="flex items-center gap-3" data-remove-subject>
      <ExclusionPicture {row} large={true} />
      <span class="min-w-0 font-semibold break-words">{shownName(exclusionName(row))}</span>
    </div>
  {/if}
  <p class="text-hint text-muted-foreground" data-remove-text><RichText {text} /></p>
  {#snippet footer()}
    <TextButton
      label={t.common_cancel()}
      icon={IconName.X}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={false}
      onclick={onclose}
    />
    {#if several}
      {#each PLATFORM_EXCLUSION_SIDES.filter( (view) => live.includes(view.side) ) as view (view.side)}
        <TextButton
          label={view.removeLabel()}
          icon={IconName.MINUS}
          variant={ButtonVariant.DANGER_GHOST}
          size={ButtonSize.MD}
          type={ButtonType.BUTTON}
          disabled={false}
          onclick={() => remove([view.side])}
        />
      {/each}
    {/if}
    <TextButton
      label={several ? t.exclusions_remove_everywhere() : t.confirm_remove()}
      icon={IconName.TRASH}
      variant={ButtonVariant.DANGER}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={false}
      onclick={() => remove(live)}
    />
  {/snippet}
</Dialog>
