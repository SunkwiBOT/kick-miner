// ! The catalogue the demo shows, in the shape the product site's public `/api/<platform>/drops`
// (and `/badges`, `/rewards`, for a platform with them) answer. A host page embedding the demo
// may hand its own cached copy through `window.__DEMO_CATALOGUE_READY__`; this module never
// fetches anything itself and spends no visitor's anonymous quota. Without it, the app's committed
// fixture (`demo-fixture.json` beside the app's own demo files, written by `ui/demo-fixture.mjs`)
// is shown, every date moved by the time since its `referenceAt`, so its campaigns stay running.
import fixtureText from "./demo-fixture.json?raw";

export type DemoCatalogueType = {
  drops: unknown;
  badges?: unknown;
  rewards?: unknown;
};

export type DemoFixtureType = DemoCatalogueType & { referenceAt: string };

declare global {
  // oxlint-disable-next-line typescript/consistent-type-definitions
  interface Window {
    __DEMO_CATALOGUE_READY__?: Promise<DemoCatalogueType | null>;
  }
}

const ISO_DATE = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(?:\.\d+)?Z$/;

// ! Every ISO date anywhere in the value, moved by `by` milliseconds; anything else kept as is.
export const shiftDates = (value: unknown, by: number): unknown => {
  if (typeof value === "string") {
    return ISO_DATE.test(value) ? new Date(Date.parse(value) + by).toISOString() : value;
  }

  if (Array.isArray(value)) {
    return value.map((item) => shiftDates(item, by));
  }

  if (value !== null && typeof value === "object") {
    return Object.fromEntries(
      Object.entries(value).map(([key, item]) => [key, shiftDates(item, by)]),
    );
  }

  return value;
};

// ! The committed fixture alone, at once: what the demo starts from before a host page answers.
export const demoFixture = (now: number): DemoCatalogueType => {
  const { referenceAt, ...catalogue } = JSON.parse(fixtureText) as DemoFixtureType;

  return shiftDates(catalogue, now - Date.parse(referenceAt)) as DemoCatalogueType;
};

const readHost = async (): Promise<DemoCatalogueType | null> => {
  try {
    return (await window.__DEMO_CATALOGUE_READY__) ?? null;
  } catch (e: unknown) {
    return null;
  }
};

export const readDemoCatalogue = async (now = Date.now()): Promise<DemoCatalogueType> =>
  (await readHost()) ?? demoFixture(now);
