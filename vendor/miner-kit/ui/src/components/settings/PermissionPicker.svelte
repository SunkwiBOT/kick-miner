<script lang="ts">
  import { Checkbox } from "$lib/components/ui/checkbox";
  import { cn } from "$lib/utils";
  import LiveText from "../ui/LiveText.svelte";
  import TextButton from "../ui/TextButton.svelte";
  import InlineCode from "../ui/InlineCode.svelte";
  import RichText from "../ui/RichText.svelte";
  import { selectedCount } from "../ui/selection.utils";
  import { ButtonSize, ButtonType, ButtonVariant } from "../ui/button.constants";
  import { IconName } from "../../lib/icons.constants";
  import { LocalApiPermission } from "../../lib/bindings/LocalApiPermission";
  import { t } from "../../lib/i18n/i18n.svelte";
  import {
    PERMISSION_GROUP_LABELS,
    PERMISSION_DESCRIPTIONS,
  } from "../../lib/permissions/labels.utils";
  import { PERMISSION_GROUPS, permissionId } from "../../lib/permissions/permissions.constants";
  import { edgeFade } from "../ui/edge-fade.utils";
  import { ROW_HOVER_CLASSES, ROW_SURFACE_CLASSES, WINDOW_LIST_CLASSES } from "../ui/ui.constants";

  type PermissionPickerPropsType = {
    permissions: LocalApiPermission[];
    label: string;
    onchange: (permissions: LocalApiPermission[]) => void;
  };

  let { permissions, label, onchange }: PermissionPickerPropsType = $props();

  const all = Object.values(LocalApiPermission);
  const chosen = $derived(new Set(permissions));

  const groupCount = (group: (typeof PERMISSION_GROUPS)[number]): number =>
    group.permissions.filter((permission) => chosen.has(permission)).length;

  const toggleGroup = (group: (typeof PERMISSION_GROUPS)[number], checked: boolean): void => {
    const rest = permissions.filter((permission) => !group.permissions.includes(permission));

    onchange(checked ? [...rest, ...group.permissions] : rest);
  };

  const togglePermission = (permission: LocalApiPermission, checked: boolean): void =>
    onchange(
      checked ? [...permissions, permission] : permissions.filter((item) => item !== permission),
    );
</script>

<div class="flex flex-col overflow-hidden rounded-lg border">
  <div class="flex flex-wrap items-center justify-between gap-2 border-b bg-muted/50 px-3 py-2">
    <LiveText
      live={selectedCount(permissions.length, all.length)}
      class="text-hint text-muted-foreground"
    />
    <div class="flex flex-wrap gap-1.5">
      <TextButton
        label={t.common_select_all()}
        icon={IconName.CHECK}
        variant={ButtonVariant.OUTLINE}
        size={ButtonSize.SM}
        type={ButtonType.BUTTON}
        disabled={all.every((permission) => chosen.has(permission))}
        onclick={() => onchange(all)}
      />
      <TextButton
        label={t.common_select_none()}
        icon={IconName.X}
        variant={ButtonVariant.OUTLINE}
        size={ButtonSize.SM}
        type={ButtonType.BUTTON}
        disabled={permissions.length === 0}
        onclick={() => onchange([])}
      />
    </div>
  </div>
  <div
    class={cn("flex flex-col overflow-y-auto", WINDOW_LIST_CLASSES)}
    aria-label={label}
    {@attach edgeFade}
  >
    {#each PERMISSION_GROUPS as group (group.group)}
      {@const count = groupCount(group)}
      {@const complete = count === group.permissions.length}
      <div class="flex shrink-0 flex-col border-b last:border-b-0">
        <!-- ! The checkbox already says it's selected: a checked row keeps only its hover tint, never
        a lit background too. -->
        <label
          class={cn(
            "flex min-h-11 cursor-pointer items-center gap-3 px-3 py-2",
            ROW_SURFACE_CLASSES,
            ROW_HOVER_CLASSES,
          )}
        >
          <Checkbox
            checked={complete}
            indeterminate={count > 0 && !complete}
            onCheckedChange={(checked) => toggleGroup(group, checked === true)}
          />
          <span class="font-semibold">{PERMISSION_GROUP_LABELS[group.group]()}</span>
        </label>
        <ul class="m-0 flex list-none flex-col p-0">
          {#each group.permissions as permission (permission)}
            <li>
              <label
                class={cn(
                  "flex min-h-11 cursor-pointer items-start gap-3 py-2 pr-3 pl-9",
                  ROW_SURFACE_CLASSES,
                  ROW_HOVER_CLASSES,
                )}
              >
                <Checkbox
                  checked={chosen.has(permission)}
                  onCheckedChange={(checked) => togglePermission(permission, checked === true)}
                />
                <div class="flex min-w-0 flex-1 flex-wrap items-baseline gap-x-3 gap-y-0.5">
                  <span class="text-sm">
                    <RichText text={PERMISSION_DESCRIPTIONS[permission]()} />
                  </span>
                  <InlineCode text={permissionId(permission)} />
                </div>
              </label>
            </li>
          {/each}
        </ul>
      </div>
    {/each}
  </div>
</div>
