<script lang="ts">
  import { GUIDE_FAKE_SESSION_TOKEN, PasteGuideTarget } from "../../lib/guide/step-guide.constants";
  import { guideRing, type StepGuideFrameType } from "../../lib/guide/step-guide.utils";
  import { t } from "../../lib/i18n/i18n.svelte";
  import GuideStage from "./GuideStage.svelte";

  // ! Kick Miner's own paste field: the last step of every guide hands the copied value back to the
  // app (`PASTE_STEP`).
  let { step, target, caption, done, pressed, browser }: StepGuideFrameType = $props();
</script>

<GuideStage
  {caption}
  {target}
  layout={[step, browser, done]}
  {done}
  {pressed}
  class="flex flex-col gap-3 bg-card p-4"
>
  <p class="text-sm font-semibold">{t.accounts_add()}</p>
  <div
    class={`min-h-20 flex-1 rounded-md border border-input bg-background p-2 font-mono text-xs break-all ${guideRing(
      target,
      PasteGuideTarget.FIELD,
    )}`}
    data-guide-target={PasteGuideTarget.FIELD}
  >
    {#if done >= 1}{GUIDE_FAKE_SESSION_TOKEN}{/if}
  </div>
  <div class="flex justify-end">
    <span
      class={`rounded-md bg-primary px-3 py-1.5 text-xs font-semibold text-primary-foreground ${guideRing(
        target,
        PasteGuideTarget.IMPORT_BUTTON,
      )}`}
      data-guide-target={PasteGuideTarget.IMPORT_BUTTON}
    >
      {t.common_next()}
    </span>
  </div>
</GuideStage>
