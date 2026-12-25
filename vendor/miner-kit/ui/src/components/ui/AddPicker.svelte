<script lang="ts" generics="T">
  import type { Snippet } from "svelte";

  import type { SearchResponseType } from "../../lib/bindings/SearchResponseType";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import type { TextPersonType } from "../../lib/text.utils";
  import AddSearch from "./AddSearch.svelte";
  import Dialog from "./Dialog.svelte";
  import TextButton from "./TextButton.svelte";
  import { ButtonSize, ButtonType, ButtonVariant } from "./button.constants";

  // ! A module's « Add … » button, for its header, and the search dialog it opens: `label` names
  // both, `description` the account it adds to. Picking an offer closes the dialog. `icon`: another
  // than the « + », for a pick that adds nothing.
  type AddPickerPropsType = {
    label: string;
    icon?: IconName;
    open?: boolean;
    placeholder: string;
    description: string;
    people: TextPersonType[];
    remote: boolean;
    offers: (query: string, found: SearchResponseType) => T[];
    key: (offer: T) => string;
    name: (offer: T) => string;
    taken: (offer: T) => boolean;
    details: (offer: T) => string[];
    lead?: Snippet<[T]>;
    badges?: Snippet<[T]>;
    onpick: (offer: T) => void;
  };

  let {
    label,
    icon = IconName.PLUS,
    open = $bindable(false),
    placeholder,
    description,
    people,
    remote,
    offers,
    key,
    name,
    taken,
    details,
    lead,
    badges,
    onpick,
  }: AddPickerPropsType = $props();

  const close = (): void => {
    open = false;
  };
</script>

<span class="contents" data-add-picker>
  <TextButton
    {label}
    {icon}
    variant={ButtonVariant.OUTLINE}
    size={ButtonSize.SM}
    type={ButtonType.BUTTON}
    disabled={false}
    onclick={() => (open = true)}
  />
</span>

<Dialog
  {open}
  title={label}
  wide={false}
  fill={true}
  dismissible={true}
  dirty={false}
  busy={false}
  closeLabel={t.common_close()}
  onclose={close}
>
  <AddSearch
    {placeholder}
    {description}
    {people}
    {remote}
    {offers}
    {key}
    {name}
    {taken}
    {details}
    {lead}
    {badges}
    onpick={(offer) => {
      close();
      onpick(offer);
    }}
  />
  {#snippet footer()}
    <TextButton
      label={t.common_cancel()}
      icon={IconName.X}
      variant={ButtonVariant.OUTLINE}
      size={ButtonSize.MD}
      type={ButtonType.BUTTON}
      disabled={false}
      onclick={close}
    />
  {/snippet}
</Dialog>
