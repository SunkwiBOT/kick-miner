#!/usr/bin/env bash
# ! Publishes the Home Assistant integration to its own repository, only when something other than
# its version changed since the last release there. Run at the root of the miner's release tag,
# against a checkout of that repository with its tags; `gh` and the push use GH_TOKEN and GH_REPO.
set -euo pipefail

if [ "$#" -ne 2 ]; then
  echo "usage: release-integration.sh <integration checkout> <miner's tag>" >&2
  exit 1
fi

target="$1"
miner_tag="$2"
manifest="$(git ls-files 'custom_components/*/manifest.json')"
product="$(jq -r .name hacs.json)"

in_target() { git -C "$target" "$@"; }

newest_tag() {
  in_target for-each-ref --count=1 --sort=-v:refname --format='%(refname:short)' "refs/tags/$1"
}

stage_as() {
  sed -i -E "s/^(  \"version\": )\"[^\"]*\"/\1\"$1\"/" "$target/$manifest"
  in_target add -A
}

rm -rf "${target:?}/custom_components"
# ! That repository keeps its own licence, which is not the miner's.
git archive HEAD custom_components hacs.json | tar -x -C "$target"

last="$(newest_tag '*')"

# ! The version alone is not a change: every release of the miner writes its own into the manifest.
if [ -n "$last" ]; then
  stage_as "$last"

  if in_target diff --cached --quiet "$last" -- custom_components hacs.json; then
    echo "::notice::the Home Assistant integration has not changed since $last, nothing to publish"
    exit 0
  fi
fi

if [ -z "${GH_TOKEN:-}" ]; then
  echo "::error::HA_INTEGRATION_TOKEN is not set: the integration changed since ${last:-the start} and is not published" >&2
  exit 1
fi

# ! An older release started again would publish its older code as the newest version, and a
# published version cannot be taken back.
latest="$(gh release view --repo "$GITHUB_REPOSITORY" --json tagName --jq .tagName)"

if [ "$latest" != "$miner_tag" ]; then
  echo "::error::$miner_tag is not the latest release of the miner ($latest): its integration is not published" >&2
  exit 1
fi

# ! Year, month, number: above every version the miner gave the integration, and never one of the
# miner's own to keep in step with.
month="$(date -u +%Y.%-m)"
last_of_month="$(newest_tag "$month.*")"

if [ -n "$last_of_month" ]; then
  next="$month.$((${last_of_month##*.} + 1))"
else
  next="$month.0"
fi

stage_as "$next"

# ! Nothing to commit when a run failed between the push and the release: only the release is left.
if ! in_target diff --cached --quiet; then
  in_target config user.name "github-actions[bot]"
  in_target config user.email "github-actions[bot]@users.noreply.github.com"
  in_target commit --quiet -m "chore(release): $next"
  in_target -c credential.helper='!gh auth git-credential' push --quiet origin HEAD:main
fi

notes="The integration as released with [$product $miner_tag](https://github.com/$GITHUB_REPOSITORY/releases/tag/$miner_tag), whose notes tell what is new."

if [ -n "$last" ]; then
  notes+=" [What changed in the integration's code since $last](https://github.com/$GH_REPO/compare/$last...$next)."
fi

gh release create "$next" --target "$(in_target rev-parse HEAD)" --title "$next" --notes "$notes"
echo "::notice::published the Home Assistant integration $next"
