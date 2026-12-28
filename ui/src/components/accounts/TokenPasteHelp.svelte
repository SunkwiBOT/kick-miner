<script lang="ts">
  import { t } from "../../lib/i18n/i18n.svelte";
  import Notice from "../ui/Notice.svelte";
  import { NoticeTone } from "../ui/ui.constants";
</script>

<Notice tone={NoticeTone.INFO} text={t.login_security_note()} />
