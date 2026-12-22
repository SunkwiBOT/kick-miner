<script lang="ts">
  // ! A placeholder line or block of an imitated page, the look of a page still loading.
  let { class: className }: { class: string } = $props();
</script>

<span class={`block rounded-xs ${className}`}></span>
