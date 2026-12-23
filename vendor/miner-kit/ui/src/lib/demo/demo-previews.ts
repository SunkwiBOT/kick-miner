// ! The notification previews the miner's own code rendered for the demo (`npm run
// demo:previews`, `miner-core/examples/export-demo-previews.rs`): one file per language, loaded
// when the settings page first asks, each format the page can ask for under its own key, one
// preview per demo account (`DEMO_ACCOUNT_CHANNELS`, in order) then the stream change several of
// them tell together. A line the visitor edits has no preview: only the miner renders a template
// it has not seen.
import { NotificationMode } from "../bindings/NotificationMode";
import type { NotificationPreviewEntryType } from "../bindings/NotificationPreviewEntryType";
import type { NotificationPreviewRequestType } from "../bindings/NotificationPreviewRequestType";
import type { NotificationPreviewType } from "../bindings/NotificationPreviewType";
import type { NotificationSampleType } from "../bindings/NotificationSampleType";
import { Language } from "../i18n/i18n.constants";
import { DAY_MS } from "../time/time.constants";
import { formatShortDateTime } from "../time/time.utils";
import { DEMO_ACCOUNT_CHANNELS } from "./demo-fixtures";
import { CORE_LIMITS } from "./demo-state";
import { PREVIEW_FILES, type PreviewVariantsType } from "./demo-preview-files";

// ! The export's own markers (`VERSION_MARKER`, `DEADLINE_MARKER`, an empty `timestamp`).
const VERSION_MARKER = "{version}";
const DEADLINE_MARKER = "{deadline}";
// ! The miner's own sample waits this long (`SAMPLE_CLAIM_HOURS`).
const DEADLINE_MS = 3 * DAY_MS;
const FALLBACK_LANGUAGE = "en";

const fileOf = (language: string): (() => Promise<PreviewVariantsType>) | undefined => {
  const wanted = `./previews/${language}.json`.toLowerCase();
  const path = Object.keys(PREVIEW_FILES).find((candidate) => candidate.toLowerCase() === wanted);

  return path ? PREVIEW_FILES[path] : undefined;
};

// ! The normal message always shows its picture: the export keeps one variant of it.
const variantKey = ({ format, identity }: NotificationPreviewRequestType): string =>
  `${format.mode}|${format.mode !== NotificationMode.NORMAL && format.show_image}|${identity}`;

const withDemoMoment = (
  preview: NotificationPreviewType,
  moment: string,
): NotificationPreviewType => {
  const shown = JSON.parse(
    JSON.stringify(preview)
      .replaceAll(VERSION_MARKER, __APP_VERSION__)
      .replaceAll(DEADLINE_MARKER, formatShortDateTime(Date.parse(moment) + DEADLINE_MS)),
  ) as NotificationPreviewType;

  if (shown.discord.timestamp !== undefined) {
    shown.discord.timestamp = moment;
  }

  return shown;
};

// ! The export read as many accounts as the miner reads samples.
const RENDERED = Math.min(DEMO_ACCOUNT_CHANNELS.length, CORE_LIMITS.notify_preview_samples_max);

// ! The demo's accounts draw their pictures in the page, which the export never sees: the footer
// that signs a message with its account's picture takes the account's own.
const signedBy = (preview: NotificationPreviewType, avatar: string): NotificationPreviewType => {
  const footer = preview.discord.footer;

  return footer?.icon_url
    ? { ...preview, discord: { ...preview.discord, footer: { ...footer, icon_url: avatar } } }
    : preview;
};

// ! Each sample the page asks for gets its own account's preview, under that account's picture
// when it posts as the account; an account the export never saw (one the visitor added) takes the
// rendered one at its place in the turn.
const forSamples = (
  previews: NotificationPreviewType[],
  samples: NotificationSampleType[],
  identity: boolean,
): NotificationPreviewType[] => [
  ...samples.map((sample, index) => {
    const at = DEMO_ACCOUNT_CHANNELS.findIndex(
      (channel) => channel.displayName === sample.account_name,
    );
    const rendered = previews[at >= 0 && at < RENDERED ? at : index % RENDERED];

    if (!sample.account_avatar) {
      return rendered;
    }

    const preview = signedBy(rendered, sample.account_avatar);

    return identity ? { ...preview, avatar: sample.account_avatar } : preview;
  }),
  ...previews.slice(RENDERED),
];

export const demoPreviews = async (
  request: NotificationPreviewRequestType,
): Promise<NotificationPreviewEntryType[]> => {
  // ! `AUTO` is the system's language for the miner: the browser's, for the demo.
  const load =
    (request.language === Language.AUTO ? navigator.languages : [request.language])
      .flatMap((tag) => [tag, tag.split("-")[0] ?? tag])
      .map(fileOf)
      .find((found) => found !== undefined) ?? fileOf(FALLBACK_LANGUAGE);
  const entries = load ? ((await load())[variantKey(request)] ?? []) : [];
  const moment = new Date().toISOString();
  const custom = request.format.mode === NotificationMode.CUSTOM;

  return entries.map((entry) => ({
    ...entry,
    previews:
      custom && Object.hasOwn(request.format.templates, entry.event)
        ? []
        : forSamples(entry.previews, request.samples, request.identity).map((preview) =>
            withDemoMoment(preview, moment),
          ),
  }));
};
