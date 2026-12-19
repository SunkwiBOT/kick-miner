#!/usr/bin/env python3
"""Fails when the tree about to be released publicly holds Miner Connect's extension sources.

The extension is closed source (docs/MINER-CONNECT.md): only its userscript, the session
format and the server side live here. Run by the release before anything is tagged:
`python3 .github/check-public-tree.py`. It reads the files git tracks, so the git-ignored
local tests never count.
"""

import json
import re
import subprocess
import sys

# ! Folders and files only a WebExtension build has.
EXTENSION_PATHS = re.compile(
    r"(^|/)extension/"
    r"|(^|/)wxt\.config\.[cm]?[jt]s$"
    r"|(^|/)(background|content|handoff-store|site-session|browser-api)\.[cm]?[jt]sx?$"
    r"|(^|/)popup\.html$"
)

# ! A WebExtension API call: a browser extension's code, which nothing public here may hold.
EXTENSION_API = re.compile(
    r"\b(?:chrome|browser)\.(?:runtime|cookies|tabs|action|permissions|scripting|windows)\b"
    r"|\b(?:chrome|browser)\.storage\.(?:session|local|sync)\b"
    r"|\bdefine(?:Background|ContentScript)\s*\("
)
CODE_FILE = re.compile(r"\.(?:[cm]?[jt]sx?|svelte|vue|html)$")

def tracked_files() -> list[str]:
    output = subprocess.run(
        ["git", "ls-files", "-z"], check=True, capture_output=True, text=True
    ).stdout
    return [path for path in output.split("\0") if path]

def problems_of(path: str) -> list[str]:
    found = []

    if EXTENSION_PATHS.search(path):
        found.append(f"{path}: an extension source file")

    if path.endswith("manifest.json"):
        try:
            with open(path, encoding="utf-8") as file:
                if "manifest_version" in json.load(file):
                    found.append(f"{path}: a browser extension's manifest")
        except (OSError, ValueError):
            pass

    if CODE_FILE.search(path):
        try:
            with open(path, encoding="utf-8") as file:
                for number, line in enumerate(file, start=1):
                    if EXTENSION_API.search(line):
                        found.append(f"{path}:{number}: a WebExtension API call")
        except (OSError, UnicodeDecodeError):
            pass

    return found

def main() -> int:
    problems = [problem for path in tracked_files() for problem in problems_of(path)]

    for problem in problems:
        print(f"::error::{problem}")

    if problems:
        print(
            "Miner Connect's extension is closed source (docs/MINER-CONNECT.md): "
            "its sources never ship in a public release.",
            file=sys.stderr,
        )
        return 1

    print("No extension source in the tree.")
    return 0

if __name__ == "__main__":
    sys.exit(main())
