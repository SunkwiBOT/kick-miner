// ! Writes the demo's committed catalogue (`ui/src/lib/demo/demo-fixture.json`, read by
// `src/lib/demo/demo-catalogue.ts`) from the product site's public API, read-only and anonymous:
// `/api/<platform>/drops`, and `/badges` and `/rewards` where the platform has them. Entries
// already over at the read are left out and every list is cut short, so the file stays small and
// the same read always writes the same file; `referenceAt` is the read's own time. An entry's
// `webUrl` keeps its path alone: the app puts it on its own product site.
// Usage, from the app's root: node vendor/miner-kit/ui/demo-fixture.mjs <twitch|kick> [site origin]

import { writeFileSync } from "node:fs";
import { join } from "node:path";

const [platform, origin = "https://drops.sunkwi.com"] = process.argv.slice(2);
const PARTS = ["drops", "badges", "rewards"];
// ! The top list of each answer (games, badges, campaigns), then any list inside an entry.
const TOP_LIMIT = { drops: 24, badges: 48, rewards: 8 };
const INNER_LIMIT = 8;
const END_KEYS = ["endAt", "endsAt"];
const OUT = join(process.cwd(), "ui/src/lib/demo/demo-fixture.json");

if (platform !== "twitch" && platform !== "kick") {
  process.stderr.write(
    "usage: node vendor/miner-kit/ui/demo-fixture.mjs <twitch|kick> [site origin]\n",
  );
  process.exit(2);
}

const read = async (part) => {
  const response = await fetch(`${origin}/api/${platform}/${part}`, {
    headers: { accept: "application/json" },
  });

  if (response.status === 404) {
    return null;
  }

  if (!response.ok) {
    throw new Error(`${part}: ${response.status} ${await response.text()}`);
  }

  return response.json();
};

const over = (entry, at) =>
  END_KEYS.some((key) => typeof entry?.[key] === "string" && Date.parse(entry[key]) < at);

const sitePath = (url) => {
  const { pathname, search, hash } = new URL(url);

  return `${pathname}${search}${hash}`;
};

const trimmed = (value, at) => {
  if (Array.isArray(value)) {
    return value
      .filter((item) => !over(item, at))
      .slice(0, INNER_LIMIT)
      .map((item) => trimmed(item, at));
  }

  if (value !== null && typeof value === "object") {
    return Object.fromEntries(
      Object.entries(value).map(([key, item]) => [
        key,
        key === "webUrl" && typeof item === "string" ? sitePath(item) : trimmed(item, at),
      ]),
    );
  }

  return value;
};

// ! A badge with something to mine (`requirement`) goes before one without, so a cut list keeps them.
const ranked = (list) => [
  ...list.filter((item) => item?.requirement !== null),
  ...list.filter((item) => item?.requirement === null),
];

const answers = Object.fromEntries(
  await Promise.all(PARTS.map(async (part) => [part, await read(part)])),
);
const referenceAt = answers.drops?.refreshedAt ?? new Date().toISOString();
const at = Date.parse(referenceAt);
const fixture = { referenceAt };

for (const part of PARTS) {
  const answer = answers[part];

  if (!answer) {
    continue;
  }

  fixture[part] = Object.fromEntries(
    Object.entries(answer)
      .filter(([key]) => key !== "rateLimit")
      .map(([key, value]) => [
        key,
        Array.isArray(value)
          ? ranked(value.filter((item) => !over(item, at)))
              .slice(0, TOP_LIMIT[part])
              .map((item) => trimmed(item, at))
          : value,
      ]),
  );
}

writeFileSync(OUT, `${JSON.stringify(fixture)}\n`);
process.stdout.write(`wrote ${OUT} (${platform}, reference ${referenceAt})\n`);
