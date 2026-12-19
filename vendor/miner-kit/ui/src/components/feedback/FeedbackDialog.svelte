<script lang="ts">
  import { t } from "../../lib/i18n/i18n.svelte";
  import { feedbackText } from "../../lib/journal/feedback-text";
  import { app } from "../../lib/state/app.svelte";
  import Dialog from "../ui/Dialog.svelte";
  import RichText from "../ui/RichText.svelte";
  import FeedbackChoices from "./FeedbackChoices.svelte";

  const close = (): void => {
    app.feedbackDialog = false;
  };

  const hint = $derived(feedbackText(close));
</script>

<Dialog
  open={app.feedbackDialog}
  title={t.nav_feedback()}
  wide={false}
  dismissible={true}
  dirty={false}
  busy={false}
  closeLabel={t.common_close()}
  onclose={close}
>
  <FeedbackChoices onchosen={close} />
  <p class="text-hint text-muted-foreground"><RichText text={hint.text} links={hint.links} /></p>
</Dialog>
