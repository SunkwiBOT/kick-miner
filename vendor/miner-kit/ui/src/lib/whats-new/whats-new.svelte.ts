import { CommandName } from "../bindings/CommandName";
import { run } from "../state/session";
import { parseChangelog, changesBetween, type ReleaseChangesType } from "./whats-new.utils";

type WhatsNewStateType = {
  open: boolean;
  since: string;
  version: string;
  releases: ReleaseChangesType[];
};

// ! Kept for the page's life: the window shows once, even after the app's record of it was written.
export const whatsNew = $state<WhatsNewStateType>({
  open: false,
  since: "",
  version: "",
  releases: [],
});

let started = false;

// ! Written as soon as the window shows: a reload, another tab or another device never shows it again.
export const showWhatsNew = async (since: string, version: string): Promise<void> => {
  if (started) {
    return;
  }

  started = true;

  // ! The app's own changelog, read only once the window is due: it stays out of the main chunk.
  const { default: changelog } = await import("../../platform/changelog.md?raw");
  const releases = changesBetween(parseChangelog(changelog), since, version);

  Object.assign(whatsNew, { open: true, since, version, releases });
  void run({ command: CommandName.DISMISS_WHATS_NEW });
};
