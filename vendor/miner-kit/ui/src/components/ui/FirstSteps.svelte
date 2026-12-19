<script lang="ts" module>
  import type { Snippet } from "svelte";
  import type { IconName } from "../../lib/icons.constants";

  export type FirstStepType = { icon: IconName; title: string; text: string; action?: Snippet };
</script>

<script lang="ts">
  import Icon from "./Icon.svelte";
  import RichText from "./RichText.svelte";

  // ! An empty page for a first-time user: what the page is for, then what one can do, as cards
  // side by side over the page's width. They are choices, never numbered steps.
  type FirstStepsPropsType = {
    title: string;
    text: string;
    steps: FirstStepType[];
    after?: Snippet;
  };

  let { title, text, steps, after }: FirstStepsPropsType = $props();
</script>

<section
  class="flex flex-col gap-4 rounded-xl border border-dashed p-5 max-md:p-4"
  data-first-steps
>
  <div class="flex flex-col gap-1">
    <h2 class="text-lg font-semibold">{title}</h2>
    <p class="text-hint text-muted-foreground"><RichText {text} /></p>
  </div>
  <ul class="m-0 grid list-none grid-cols-[repeat(auto-fit,minmax(15rem,1fr))] gap-3 p-0">
    {#each steps as step (step.title)}
      <li class="flex flex-col gap-3 rounded-lg border bg-card p-4" data-first-step>
        <span class="flex flex-col gap-1">
          <strong class="inline-flex items-center gap-2 text-sm">
            <span
              class="inline-flex size-7 shrink-0 items-center justify-center rounded-md bg-primary/15 text-link"
            >
              <Icon name={step.icon} size={15} />
            </span>{step.title}
          </strong>
          <span class="text-hint text-muted-foreground"><RichText text={step.text} /></span>
        </span>
        {#if step.action}<div class="mt-auto flex flex-wrap gap-2">
            {@render step.action()}
          </div>{/if}
      </li>
    {/each}
  </ul>
  {@render after?.()}
</section>
