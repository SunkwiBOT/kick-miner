<script lang="ts">
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import { linkMarker } from "../../lib/text.utils";
  import Icon from "./Icon.svelte";
  import RichText from "./RichText.svelte";

  // ! « X is off », where a switch that is off keeps something from working: the setting's name is
  // the link, and a press anywhere on the note goes to that switch, in the spotlight.
  type OffNotePropsType = { setting: string; onopen: () => void };

  let { setting, onopen }: OffNotePropsType = $props();
</script>

<span
  class="group/link relative isolate inline-flex max-w-full items-center gap-2 rounded-md border border-dashed border-border-strong bg-muted/40 px-2.5 py-1.5 text-xs text-muted-foreground transition-colors hover:bg-accent has-focus-visible:bg-accent"
  data-off-note
>
  <Icon name={IconName.SWITCH_OFF} size={16} />
  <!-- ! The link's own hit area is the whole note. -->
  <span
    class="min-w-0 leading-snug [&_button]:outline-none [&_button]:after:absolute [&_button]:after:inset-0 [&_button]:after:rounded-md [&_button:focus-visible]:after:ring-2 [&_button:focus-visible]:after:ring-ring"
  >
    <RichText
      text={t.farm_hint_master_off({ setting: linkMarker(0) })}
      links={[{ label: setting, open: onopen, control: true }]}
    />
  </span>
  <Icon name={IconName.RIGHT} size={14} />
</span>
