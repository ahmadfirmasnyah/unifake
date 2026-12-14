"""Fail if release metadata drifts from the Cargo workspace version."""

from __future__ import annotations

import argparse
import json
from pathlib import Path
import re
import tomllib
from xml.etree import ElementTree

ROOT = Path(__file__).resolve().parent.parent


def from_toml(relative_path: str) -> dict:
    with (ROOT / relative_path).open("rb") as stream:
        return tomllib.load(stream)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("version")
    expected = parser.parse_args().version
    if not re.fullmatch(r"(?:0|[1-9]\d*)\.(?:0|[1-9]\d*)\.(?:0|[1-9]\d*)", expected):
        raise SystemExit("Provide a plain semantic version, e.g. 0.1.0.")

    versions = {
        "Cargo workspace": from_toml("Cargo.toml")["workspace"]["package"]["version"],
        "Python binding": from_toml("bindings/python/pyproject.toml")["project"]["version"],
        "Python crate": from_toml("bindings/python/Cargo.toml")["package"]["version"],
        "Node package": json.loads((ROOT / "bindings/node/package.json").read_text())["version"],
        "Node crate": from_toml("bindings/node/Cargo.toml")["package"]["version"],
    }
    pom = ROOT / "bindings/jvm/pom.xml"
    if pom.is_file():
        versions["JVM Maven artifact"] = ElementTree.parse(pom).getroot().findtext("{*}version")
    for target, version in versions.items():
        if version != expected:
            raise SystemExit(f"{target}: {version!r}, expected {expected!r}")
    go_lines = (ROOT / "bindings/go/go.mod").read_text().splitlines()
    if not go_lines or go_lines[0] != "module github.com/ahmadfirmasnyah/unifake/bindings/go":
        raise SystemExit("Unexpected Go module path; release tag prefix must be reviewed.")
    print(f"Verified {expected} across {len(versions)} manifests.")
    print(f"Planned Go tag: bindings/go/v{expected} (not created).")


if __name__ == "__main__":
    main()
