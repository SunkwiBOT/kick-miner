<script lang="ts">
  import { Button } from "$lib/components/ui/button";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { IconName } from "../../lib/icons.constants";
  import Icon from "../ui/Icon.svelte";
  import { PAGE_CONTENT_ID } from "./layout.constants";

  // ! Focus moved by hand: the address's hash names a settings section, never this target.
  const skip = (event: MouseEvent): void => {
    event.preventDefault();
    document.getElementById(PAGE_CONTENT_ID)?.focus();
  };
</script>

<!-- ! The first Tab stop, shown only while focused: past the banners and the navigation, into the page. -->
<Button
  href={`#${PAGE_CONTENT_ID}`}
  class="sr-only focus:not-sr-only focus:fixed focus:top-2 focus:left-2 focus:z-50"
  onclick={skip}
>
  <Icon name={IconName.ARROW_DOWN} size={16} />{t.skip_to_content()}
</Button>
