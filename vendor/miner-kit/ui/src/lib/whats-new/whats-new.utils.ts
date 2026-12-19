import {
  CHANGE_SECTIONS,
  CHANGE_SECTION_TITLES,
  CHANGELOG_RELEASE_HEADING,
  CHANGELOG_SECTION_HEADING,
  NUMERIC_IDENTIFIER,
  VERSION_PATTERN,
  type ChangeSection,
} from "./whats-new.constants";

export type VersionType = { core: [string, string, string]; pre: string[] };

export type ChangeListType = { section: ChangeSection; markdown: string };

export type ReleaseChangesType = { version: string; changes: ChangeListType[] };

type ReleaseDraftType = { version: string; lines: Map<ChangeSection, string[]> };

export const parseVersion = (text: string): VersionType | null => {
  const found = VERSION_PATTERN.exec(text.trim());

  if (!found) {
    return null;
  }

  const [, major, minor, patch, pre] = found;

  return { core: [major, minor, patch], pre: pre ? pre.split(".") : [] };
};

// ! Numeric identifiers carry no leading zero: the longer one is the larger, whatever its size.
const compareNumbers = (a: string, b: string): number =>
  a.length - b.length || (a < b ? -1 : a > b ? 1 : 0);

const compareIdentifiers = (a: string, b: string): number => {
  const aNumeric = NUMERIC_IDENTIFIER.test(a);
  const bNumeric = NUMERIC_IDENTIFIER.test(b);

  if (aNumeric && bNumeric) {
    return compareNumbers(a, b);
  }

  if (aNumeric !== bNumeric) {
    return aNumeric ? -1 : 1;
  }

  return a < b ? -1 : a > b ? 1 : 0;
};

// ! Semantic Versioning precedence: a pre-release comes before its release, build metadata counts for nothing.
export const compareVersions = (a: VersionType, b: VersionType): number => {
  for (let index = 0; index < a.core.length; index += 1) {
    const order = compareNumbers(a.core[index], b.core[index]);

    if (order !== 0) {
      return order;
    }
  }

  if (a.pre.length === 0 || b.pre.length === 0) {
    return b.pre.length - a.pre.length;
  }

  for (let index = 0; index < Math.min(a.pre.length, b.pre.length); index += 1) {
    const order = compareIdentifiers(a.pre[index], b.pre[index]);

    if (order !== 0) {
      return order;
    }
  }

  return a.pre.length - b.pre.length;
};

const finish = (draft: ReleaseDraftType): ReleaseChangesType => ({
  version: draft.version,
  changes: CHANGE_SECTIONS.flatMap((section) => {
    const markdown = (draft.lines.get(section) ?? []).join("\n").trim();

    return markdown ? [{ section, markdown }] : [];
  }),
});

// ! The app's bundled changelog: one `## v<version>` per release, its `### Features`, `### Fixes`
// and `### Changes` lists. Text outside those sections is the release's download notes, not a change.
export const parseChangelog = (markdown: string): ReleaseChangesType[] => {
  const releases: ReleaseChangesType[] = [];
  let draft: ReleaseDraftType | null = null;
  let section: ChangeSection | null = null;

  for (const line of markdown.split(/\r?\n/)) {
    const release = CHANGELOG_RELEASE_HEADING.exec(line);

    if (release) {
      if (draft) {
        releases.push(finish(draft));
      }

      const version = parseVersion(release[1]);

      draft = version ? { version: release[1].trim().replace(/^v/, ""), lines: new Map() } : null;
      section = null;
      continue;
    }

    const heading = CHANGELOG_SECTION_HEADING.exec(line);

    if (heading) {
      section = CHANGE_SECTION_TITLES[heading[1].toLowerCase()] ?? null;
      continue;
    }

    if (draft && section) {
      const lines = draft.lines.get(section) ?? [];

      lines.push(line);
      draft.lines.set(section, lines);
    }
  }

  if (draft) {
    releases.push(finish(draft));
  }

  return releases;
};

// ! Newest first, every release after `since` up to `current`; one that lists no change is left out.
export const changesBetween = (
  releases: ReleaseChangesType[],
  since: string,
  current: string,
): ReleaseChangesType[] => {
  const from = parseVersion(since);
  const to = parseVersion(current);

  if (!from || !to) {
    return [];
  }

  const found = releases.flatMap((release) => {
    const version = parseVersion(release.version);

    return version &&
      release.changes.length > 0 &&
      compareVersions(version, from) > 0 &&
      compareVersions(version, to) <= 0
      ? [{ release, version }]
      : [];
  });

  found.sort((a, b) => compareVersions(b.version, a.version));

  return found
    .filter(
      (item, index) => index === 0 || compareVersions(found[index - 1].version, item.version) !== 0,
    )
    .map((item) => item.release);
};
