// ! The version a dashboard build shows (`__APP_VERSION__`): the app's own `package.json`, except
// for the demo, which shows the latest published release (the release workflow writes the real
// version only into the tagged commit, never merged back), read from the repo's own tags instead
// of a hand-copied number; an app with no release yet shows its `package.json` there too.
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { join } from "node:path";

const DEMO_MODE = "demo";

const packageVersion = (repoRoot) =>
  JSON.parse(readFileSync(join(repoRoot, "package.json"), "utf8")).version;

const latestReleaseVersion = (repoRoot) => {
  try {
    execFileSync("git", ["fetch", "--tags", "--quiet"], { cwd: repoRoot, stdio: "ignore" });
  } catch {
    // ! Offline or no remote: fall through to whatever tags are already local.
  }

  try {
    const latest = execFileSync("git", ["tag", "--list", "v*", "--sort=-v:refname"], {
      cwd: repoRoot,
      encoding: "utf8",
    })
      .split("\n")
      .map((line) => line.trim())
      .find(Boolean);

    return latest?.replace(/^v/, "");
  } catch {
    return undefined;
  }
};

export const buildVersion = (repoRoot, mode) =>
  (mode === DEMO_MODE ? latestReleaseVersion(repoRoot) : undefined) ?? packageVersion(repoRoot);
