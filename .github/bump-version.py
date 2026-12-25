#!/usr/bin/env python3
from __future__ import annotations

import json
import re
import subprocess
import sys
from pathlib import Path

USAGE = """usage:
    python3 .github/bump-version.py --current                # the version the project declares
    python3 .github/bump-version.py --check-next 0.2.0       # may it follow the last release?
    python3 .github/bump-version.py --check-changelog 0.2.0  # does the bundled changelog carry its notes?
    python3 .github/bump-version.py 0.2.0                    # write it everywhere"""

APP_DIR = Path(__file__).resolve().parent.parent
TAURI_CONF = APP_DIR / "src-tauri" / "tauri.conf.json"
WORKSPACE_CARGO = APP_DIR / "Cargo.toml"
CARGO_LOCK = APP_DIR / "Cargo.lock"
PACKAGE_JSON = APP_DIR / "package.json"
PACKAGE_LOCK = APP_DIR / "package-lock.json"
LOCAL_API_DOC = APP_DIR / "docs" / "LOCAL-API.md"
CHANGELOG = APP_DIR / "ui" / "src" / "platform" / "changelog.md"
CORE_LIB = APP_DIR / "miner-core" / "src" / "lib.rs"
VERSION_PATTERN = r"\d+\.\d+\.\d+"


def app_name() -> str:
    return json.loads(PACKAGE_JSON.read_text(encoding="utf-8"))["name"]


def product_name() -> str:
    return json.loads(TAURI_CONF.read_text(encoding="utf-8"))["productName"]


# ! The Home Assistant integration has its own repository, but one installed from this one before
# still gets the tag of each release: the Marketplace reads its version from the manifest.
def ha_manifest() -> Path:
    return APP_DIR / "custom_components" / app_name().replace("-", "_") / "manifest.json"


def unreleased_version() -> str:
    found = re.search(
        r'^pub const UNRELEASED_VERSION: &str = "([^"]+)";',
        CORE_LIB.read_text(encoding="utf-8"),
        flags=re.MULTILINE,
    )

    if not found:
        raise SystemExit(f"UNRELEASED_VERSION not found in {CORE_LIB.relative_to(APP_DIR)}")

    return found.group(1)


def current_version() -> str:
    return json.loads(TAURI_CONF.read_text(encoding="utf-8"))["version"]


def released_versions() -> list[str]:
    try:
        output = subprocess.run(
            ["git", "tag", "--list", "v*", "--sort=-v:refname"],
            cwd=APP_DIR,
            capture_output=True,
            text=True,
            check=True,
        ).stdout
    except (OSError, subprocess.CalledProcessError):
        return []

    return [line.strip().removeprefix("v") for line in output.splitlines() if line.strip()]


def check_next(candidate: str) -> str | None:
    if not re.fullmatch(VERSION_PATTERN, candidate):
        raise SystemExit(f"invalid version: {candidate!r} (expected X.Y.Z)")

    if candidate == unreleased_version():
        raise SystemExit(
            f"v{candidate} is the version every branch declares, never a release "
            "(UNRELEASED_VERSION): a build carrying it opens the -dev data folder"
        )

    released = released_versions()

    if candidate in released:
        raise SystemExit(f"v{candidate} is already published")

    if not released:
        return None

    major, minor, patch = (int(part) for part in released[0].split("."))
    allowed = {
        f"{major}.{minor}.{patch + 1}",
        f"{major}.{minor + 1}.0",
        f"{major + 1}.0.0",
    }

    if candidate not in allowed:
        raise SystemExit(
            f"v{candidate} does not follow v{released[0]}: "
            f"expected one of {', '.join(sorted(allowed))}"
        )

    return released[0]


def changelog_sections() -> dict[str, list[str]]:
    sections: dict[str, list[str]] = {}
    lines: list[str] | None = None

    for line in CHANGELOG.read_text(encoding="utf-8").splitlines():
        heading = re.fullmatch(r"## (.+?)\s*", line)

        if heading:
            lines = sections.setdefault(heading.group(1), [])
        elif lines is not None:
            lines.append(line)

    return sections


# ! The « What's new » window lists only the `## v<version>` sections: a release whose notes
# still sit under « Unreleased » would show its users nothing new.
def check_changelog(version: str) -> None:
    if not re.fullmatch(VERSION_PATTERN, version):
        raise SystemExit(f"invalid version: {version!r} (expected X.Y.Z)")

    path = CHANGELOG.relative_to(APP_DIR)
    sections = changelog_sections()
    notes = sections.get(f"v{version}")

    if notes is None:
        raise SystemExit(f"{path} has no « ## v{version} » section: rename « ## Unreleased » to it")

    if not any(line.startswith("- ") for line in notes):
        raise SystemExit(f"{path}: « ## v{version} » lists no change")

    if any(line.strip() for line in sections.get("Unreleased", [])):
        raise SystemExit(f"{path}: « ## Unreleased » still holds notes: move them under « ## v{version} »")


def write_json_version(path: Path, version: str, changed: list[str]) -> None:
    text = path.read_text(encoding="utf-8")
    updated, count = re.subn(
        r'^(\s*"version":\s*)"[^"]*"',
        rf'\1"{version}"',
        text,
        count=1,
        flags=re.MULTILINE,
    )
    if count and updated != text:
        path.write_text(updated, encoding="utf-8")
        changed.append(str(path.relative_to(APP_DIR)))


def write_version(version: str) -> list[str]:
    if not re.fullmatch(VERSION_PATTERN, version):
        raise SystemExit(f"invalid version: {version!r} (expected X.Y.Z)")

    changed: list[str] = []
    packages = (app_name(), "miner-core", "miner-server")

    write_json_version(TAURI_CONF, version, changed)

    cargo_text = WORKSPACE_CARGO.read_text(encoding="utf-8")
    updated_cargo, count = re.subn(
        r'(^\[workspace\.package\][\s\S]*?^version = )"[^"]*"',
        rf'\1"{version}"',
        cargo_text,
        count=1,
        flags=re.MULTILINE,
    )
    if count and updated_cargo != cargo_text:
        WORKSPACE_CARGO.write_text(updated_cargo, encoding="utf-8")
        changed.append(str(WORKSPACE_CARGO.relative_to(APP_DIR)))

    lock_text = CARGO_LOCK.read_text(encoding="utf-8")
    updated_lock = lock_text

    for package in packages:
        updated_lock = re.sub(
            rf'(name = "{re.escape(package)}"\nversion = )"[^"]*"',
            rf'\1"{version}"',
            updated_lock,
        )

    if updated_lock != lock_text:
        CARGO_LOCK.write_text(updated_lock, encoding="utf-8")
        changed.append(str(CARGO_LOCK.relative_to(APP_DIR)))

    write_json_version(PACKAGE_JSON, version, changed)
    write_json_version(ha_manifest(), version, changed)

    lock_package_text = PACKAGE_LOCK.read_text(encoding="utf-8")
    updated_package_lock = re.sub(
        r'^(  "version":\s*)"[^"]*"',
        rf'\1"{version}"',
        lock_package_text,
        count=1,
        flags=re.MULTILINE,
    )
    updated_package_lock = re.sub(
        r'^(\s*"": \{\n\s*"name": "[^"]*",\n\s*"version":\s*)"[^"]*"',
        rf'\1"{version}"',
        updated_package_lock,
        count=1,
        flags=re.MULTILINE,
    )
    if updated_package_lock != lock_package_text:
        PACKAGE_LOCK.write_text(updated_package_lock, encoding="utf-8")
        changed.append(str(PACKAGE_LOCK.relative_to(APP_DIR)))

    doc_text = LOCAL_API_DOC.read_text(encoding="utf-8")
    updated_doc, count = re.subn(
        rf"^(# {re.escape(product_name())}'s local API \(for app version )[^)]*\)",
        rf"\g<1>{version})",
        doc_text,
        count=1,
        flags=re.MULTILINE,
    )
    if not count:
        raise SystemExit(f"no version line in {LOCAL_API_DOC.relative_to(APP_DIR)}")
    if updated_doc != doc_text:
        LOCAL_API_DOC.write_text(updated_doc, encoding="utf-8")
        changed.append(str(LOCAL_API_DOC.relative_to(APP_DIR)))

    return changed


def main() -> int:
    args = sys.argv[1:]

    if args == ["--current"]:
        print(current_version())

        return 0

    if len(args) == 2 and args[0] == "--check-next":
        previous = check_next(args[1])

        print(
            f"v{args[1]} follows v{previous}" if previous else f"v{args[1]} is the first release"
        )

        return 0

    if len(args) == 2 and args[0] == "--check-changelog":
        check_changelog(args[1])
        print(f"{CHANGELOG.relative_to(APP_DIR)} carries the notes of v{args[1]}")

        return 0

    if len(args) != 1:
        print(USAGE, file=sys.stderr)

        return 1

    changed = write_version(args[0])
    print(f"version {args[0]}: {', '.join(changed) if changed else 'already up to date'}")

    return 0


if __name__ == "__main__":
    raise SystemExit(main())
