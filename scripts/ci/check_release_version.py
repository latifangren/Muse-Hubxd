"""Verify a release tag matches every desktop product manifest."""

import argparse
import json
from pathlib import Path
import re
import tomllib


TAG = re.compile(r"v(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)")
ROOT = Path(__file__).resolve().parents[2]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("tag", help="The tag selected for the workflow run (vMAJOR.MINOR.PATCH).")
    args = parser.parse_args()
    if not TAG.fullmatch(args.tag):
        parser.error("expected a release tag of the form vMAJOR.MINOR.PATCH")

    version = args.tag[1:]
    manifests = {
        "desktop/package.json": lambda data: json.loads(data)["version"],
        "desktop/src-tauri/Cargo.toml": lambda data: tomllib.loads(data)["package"]["version"],
        "desktop/src-tauri/tauri.conf.json": lambda data: json.loads(data)["version"],
    }
    for name, read_version in manifests.items():
        declared = read_version((ROOT / name).read_text(encoding="utf-8"))
        if declared != version:
            parser.error(f"{name} declares {declared!r}; expected {version!r}")
    print(version)


if __name__ == "__main__":
    main()
