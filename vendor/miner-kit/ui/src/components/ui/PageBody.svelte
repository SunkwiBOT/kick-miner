<script lang="ts">
  import type { Snippet } from "svelte";

  import { PAGE_CONTENT_ID } from "../layout/layout.constants";

  type PageBodyPropsType = { children: Snippet };

  let { children }: PageBodyPropsType = $props();
</script>

<!-- ! A size container: a page's own content can fill the scroller's height with cqh units.
     A reserved gutter: a reward grid's columns never shift between a page that needs to
     scroll and one that does not. -->
<main
  id={PAGE_CONTENT_ID}
  tabindex="-1"
  class="relative flex min-h-0 flex-1 flex-col gap-5 overflow-y-auto p-6 @container-size *:shrink-0 max-md:gap-4 max-md:p-3 [scrollbar-gutter:stable] focus:outline-none"
>
  {@render children()}
</main>
