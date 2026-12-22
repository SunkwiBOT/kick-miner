<script lang="ts">
  import GuideBone from "./GuideBone.svelte";
</script>

<!-- ! kick.com, signed in: its bar with an avatar, the channels on the left, a stream and its chat. -->
<div class="flex h-full flex-col bg-(--guide-kick-page) text-white">
  <div class="flex items-center gap-3 border-b border-white/5 px-4 py-2">
    <span class="text-sm font-black tracking-tight text-(--guide-kick-green)">KICK</span>
    <GuideBone class="h-2 w-10 bg-white/15" />
    <GuideBone class="h-2 w-10 bg-white/15" />
    <GuideBone class="mx-auto h-4 w-40 rounded-full bg-white/8" />
    <GuideBone class="h-5 w-5 rounded-full bg-(--guide-kick-green)/70" />
  </div>
  <div class="flex min-h-0 flex-1 gap-3 p-3">
    <div class="flex w-24 shrink-0 flex-col gap-2.5">
      {#each [0, 1, 2, 3, 4] as index (index)}
        <div class="flex items-center gap-1.5">
          <GuideBone class="size-4 shrink-0 rounded-full bg-white/12" />
          <GuideBone class="h-1.5 flex-1 bg-white/10" />
        </div>
      {/each}
    </div>
    <div class="flex min-w-0 flex-1 flex-col gap-2">
      <GuideBone class="aspect-video w-full bg-white/6" />
      <div class="flex items-center gap-2">
        <GuideBone class="size-6 shrink-0 rounded-full bg-white/12" />
        <div class="flex flex-1 flex-col gap-1">
          <GuideBone class="h-2 w-1/2 bg-white/15" />
          <GuideBone class="h-1.5 w-1/3 bg-white/10" />
        </div>
      </div>
    </div>
    <div class="flex w-28 shrink-0 flex-col gap-2 rounded-xs bg-(--guide-kick-panel) p-2">
      {#each [0, 1, 2, 3, 4, 5] as index (index)}
        <GuideBone class={`h-1.5 bg-white/10 ${index % 2 === 0 ? "w-full" : "w-3/4"}`} />
      {/each}
    </div>
  </div>
</div>
