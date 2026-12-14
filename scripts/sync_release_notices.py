"""Mirror repository notices into packages built from subdirectories."""

from __future__ import annotations

import argparse
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TARGETS = (
    "crates/unifake",
    "bindings/go",
    "bindings/node",
    "bindings/python",
    "bindings/jvm",
    "bindings/php",
)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="Fail on missing or stale copies.")
    args = parser.parse_args()
    expected = {name: ROOT / name for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")}
    for src in sorted((ROOT / "data/locales").glob("*/PROVENANCE.md")):
        expected[f"licenses/data/{src.parent.name}/PROVENANCE.md"] = src
    if len(expected) != 7:
        raise SystemExit("Expected exactly four locale provenance documents.")

    stale: list[str] = []
    for target in TARGETS:
        base = ROOT / target
        if not base.is_dir():
            raise SystemExit(f"Package directory missing: {target}")
        package_notices = dict(expected)
        if target == "bindings/go":
            # Go module tooling looks for a conventional LICENSE filename.
            package_notices["LICENSE"] = ROOT / "LICENSE-MIT"
        for name, src in package_notices.items():
            dst = base / name
            data = src.read_bytes()
            if dst.is_file() and dst.read_bytes() == data:
                continue
            if args.check:
                stale.append(str(dst.relative_to(ROOT)))
            else:
                dst.parent.mkdir(parents=True, exist_ok=True)
                dst.write_bytes(data)
    if stale:
        raise SystemExit("Missing/stale notices:\n" + "\n".join(stale))
    print("Release notices match the source for all packages.")


if __name__ == "__main__":
    main()
