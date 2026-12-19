export enum ChangeSection {
  FEATURES = "FEATURES",
  FIXES = "FIXES",
  CHANGES = "CHANGES",
}

// ! The order the window lists them in, whatever order a release wrote them.
export const CHANGE_SECTIONS: readonly ChangeSection[] = [
  ChangeSection.FEATURES,
  ChangeSection.FIXES,
  ChangeSection.CHANGES,
];

export const CHANGE_SECTION_TITLES: Readonly<Record<string, ChangeSection>> = {
  features: ChangeSection.FEATURES,
  fixes: ChangeSection.FIXES,
  changes: ChangeSection.CHANGES,
};

// ! `## v1.18.0` opens a release; any other `##` title (the next release's placeholder) is skipped.
export const CHANGELOG_RELEASE_HEADING = /^##\s+(.+?)\s*$/;
export const CHANGELOG_SECTION_HEADING = /^###\s+(.+?)\s*$/;

// ! Semantic Versioning 2.0.0, with an optional leading `v` as the tags write it.
export const VERSION_PATTERN =
  /^v?(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-((?:0|[1-9]\d*|\d*[A-Za-z-][0-9A-Za-z-]*)(?:\.(?:0|[1-9]\d*|\d*[A-Za-z-][0-9A-Za-z-]*))*))?(?:\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?$/;

export const NUMERIC_IDENTIFIER = /^\d+$/;
