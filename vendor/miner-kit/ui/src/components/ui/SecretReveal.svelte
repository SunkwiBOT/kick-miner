<script lang="ts">
  import { t } from "../../lib/i18n/i18n.svelte";
  import CopyButton from "./CopyButton.svelte";
  import Notice from "./Notice.svelte";
  import { edgeFade } from "./edge-fade.utils";
  import { ButtonSize } from "./button.constants";
  import { CopyLayout, NoticeTone } from "./ui.constants";

  type SecretRevealPropsType = {
    id: string;
    // ! What the value is (« Token », « Secret de signature »), in the box's own bar.
    label: string;
    value: string;
    // ! Why it only shows this once, and to copy it now: a proper warning, not a muted aside.
    hint: string;
  };

  let { id, label, value, hint }: SecretRevealPropsType = $props();
</script>

<!-- ! The same reveal as the sites' own: a code box with its own bar
     (the value's name, a labelled copy button), the value shown plain underneath, with no mask
     to lift since it is already being shown this once; a warning below, never a muted aside. -->
<figure class="m-0 min-w-0 overflow-hidden rounded-xl border bg-muted">
  <figcaption
    class="flex min-h-9 items-center gap-2 border-b bg-card py-1 pr-1.5 pl-3 text-xs font-semibold text-muted-foreground"
  >
    <span class="mr-auto min-w-0 truncate">{label}</span>
    <CopyButton
      text={() => value}
      label={t.common_copy()}
      copiedLabel={t.common_copied()}
      layout={CopyLayout.LABELLED}
      size={ButtonSize.SM}
    />
  </figcaption>
  <!-- ! Focusable so a keyboard can scroll a long value. -->
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <pre
    {id}
    class="overflow-auto px-3.5 py-3 font-mono text-dense/[1.6] text-foreground outline-hidden select-all focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring focus-visible:outline-solid"
    tabindex="0"
    role="region"
    aria-label={label}
    {@attach edgeFade}>{value}</pre>
</figure>
<Notice tone={NoticeTone.WARNING} text={hint} />
