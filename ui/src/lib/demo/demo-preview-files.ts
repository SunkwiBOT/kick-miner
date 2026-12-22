import type { NotificationPreviewEntryType } from "../bindings/NotificationPreviewEntryType";

export type PreviewVariantsType = Record<string, NotificationPreviewEntryType[]>;

// ! The app's own exported previews (`npm run demo:previews`): `import.meta.glob` reads the folder
// beside the file that calls it, so the call stays in the app.
export const PREVIEW_FILES = import.meta.glob<PreviewVariantsType>("./previews/*.json", {
  import: "default",
});
