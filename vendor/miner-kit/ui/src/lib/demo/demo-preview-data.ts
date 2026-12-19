// ! What the demo's settings page asks its notification previews for, read once its catalogue is
// in (`ui/demo-previews.mjs` hands it to the app's `export-demo-previews`): the samples the page
// builds from the demo accounts, and the Journal the miner would tell each account's latest event
// of a kind from.
import type { MinerEventType } from "../bindings/MinerEventType";
import type { NotificationSampleType } from "../bindings/NotificationSampleType";
import { notificationSamples } from "../notifications/preview.utils";
import "./demo-backend";
import { buildSnapshot } from "./demo-snapshot";
import { CORE_LIMITS, demo } from "./demo-state";
import { loadLiveData } from "./demo-ticks";

export type DemoPreviewDataType = { samples: NotificationSampleType[]; events: MinerEventType[] };

export const demoPreviewData = async (): Promise<DemoPreviewDataType> => {
  await loadLiveData();

  const samples = notificationSamples(
    buildSnapshot(),
    CORE_LIMITS.notify_preview_samples_max,
    (_account, id) => demo.catalogCampaigns.find((campaign) => campaign.id === id),
  );

  return { samples, events: demo.journal };
};
