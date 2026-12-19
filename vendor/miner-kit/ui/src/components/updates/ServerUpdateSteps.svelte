<script lang="ts">
  import { t } from "../../lib/i18n/i18n.svelte";
  import { HomeAssistantAppPage } from "../../lib/home-assistant/home-assistant.constants";
  import { app } from "../../lib/state/app.svelte";
  import { strong } from "../../lib/text.utils";
  import { IMAGE_UPDATE_COMMANDS, UpdatePath } from "../../lib/updates/updates.constants";
  import { availableVersion, updatePath } from "../../lib/updates/updates.svelte";
  import { binaryUpdateCommands } from "../../lib/updates/updates.utils";
  import HomeAssistantPageButton from "../home-assistant/HomeAssistantPageButton.svelte";
  import { APP_TITLE } from "../../platform/platform.constants";
  import CopyButton from "../ui/CopyButton.svelte";
  import RichText from "../ui/RichText.svelte";
  import { ButtonSize } from "../ui/button.constants";
  import { CopyLayout } from "../ui/ui.constants";

  type UpdateStepsType = { hint: string; commands: string | null; slug: string | null } | null;

  const commandSteps = (hint: string, commands: readonly string[]): UpdateStepsType => ({
    hint,
    commands: commands.join("\n"),
    slug: null,
  });

  const steps = $derived.by((): UpdateStepsType => {
    const path = updatePath();

    if (!path) {
      return null;
    }

    const byPath: Record<UpdatePath, () => UpdateStepsType> = {
      [UpdatePath.IN_APP]: () => null,
      [UpdatePath.IN_APP_PACKAGE]: () => null,
      [UpdatePath.IMAGE]: () => commandSteps(t.updates_pull_image(), IMAGE_UPDATE_COMMANDS),
      [UpdatePath.HOME_ASSISTANT]: () => ({
        hint: t.updates_home_assistant({ appName: strong(APP_TITLE) }),
        commands: null,
        slug: app.snapshot?.home_assistant_slug ?? null,
      }),
      [UpdatePath.BINARY]: () => {
        const asset = app.snapshot?.binary_asset;
        const version = availableVersion();

        return asset && version
          ? commandSteps(t.updates_replace_binary(), binaryUpdateCommands(asset, version))
          : null;
      },
    };

    return byPath[path]();
  });
</script>

{#if steps}
  {@const { hint, commands, slug } = steps}
  <div class="flex flex-col gap-1.5">
    <p class="text-hint text-muted-foreground"><RichText text={hint} /></p>
    {#if commands}
      <div class="flex items-start gap-1 rounded-lg border bg-muted/50 py-1 ps-3 pe-1">
        <pre class="min-w-0 flex-1 py-1 font-mono text-xs whitespace-pre-wrap">{commands}</pre>
        <CopyButton
          text={() => commands}
          label={t.common_copy()}
          copiedLabel={t.common_copied()}
          layout={CopyLayout.ICON}
          size={ButtonSize.SM}
        />
      </div>
    {/if}
    {#if slug}
      <HomeAssistantPageButton
        {slug}
        page={HomeAssistantAppPage.INFO}
        label={t.updates_open_home_assistant()}
      />
    {/if}
  </div>
{/if}
