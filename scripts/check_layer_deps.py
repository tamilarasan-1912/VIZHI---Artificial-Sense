#!/usr/bin/env python3
"""
Pillar 2 CI Architecture Guard:
Parses every Cargo.toml in `crates/` and enforces strict 5-layer dependency direction:
  1. Engines (`vizhi_engine_*`) MUST NEVER depend on any other `vizhi_engine_*` or `vizhi_core`.
  2. `vizhi_types` MUST NOT depend on any other `vizhi_*` crate.
  3. `vizhi_data` and `vizhi_platform` MUST NOT depend on any engine or `vizhi_core`.
Exits non-zero if any forbidden crate dependency is detected.
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent / "crates"

FORBIDDEN_RULES = {
    "vizhi_types": lambda dep: dep.startswith("vizhi_"),
    "vizhi_data": lambda dep: dep != "vizhi_types" and dep.startswith("vizhi_"),
    "vizhi_platform": lambda dep: dep != "vizhi_types" and dep.startswith("vizhi_"),
}


def parse_crate(toml_path: Path):
    text = toml_path.read_text(encoding="utf-8")
    name_m = re.search(r'^name\s*=\s*"([^"]+)"', text, re.MULTILINE)
    crate_name = name_m.group(1) if name_m else toml_path.parent.name

    in_deps = False
    deps = []
    for line in text.splitlines():
        stripped = line.strip()
        if stripped.startswith("["):
            in_deps = stripped in ("[dependencies]", "[dev-dependencies]")
            continue
        if in_deps and "=" in stripped and not stripped.startswith("#"):
            dep = stripped.split("=", 1)[0].strip()
            deps.append(dep)
    return crate_name, deps


def main() -> int:
    violations = []
    toml_files = sorted(ROOT.rglob("Cargo.toml"))
    if not toml_files:
        print("ERROR: No Cargo.toml files found under crates/")
        return 1

    for toml_path in toml_files:
        crate, deps = parse_crate(toml_path)
        for dep in deps:
            if crate in FORBIDDEN_RULES and FORBIDDEN_RULES[crate](dep):
                violations.append(f"{crate} -> {dep} (lower layer cannot depend upward)")
            if crate.startswith("vizhi_engine_"):
                if dep.startswith("vizhi_engine_") or dep == "vizhi_core":
                    violations.append(f"{crate} -> {dep} (engines must never call each other or core)")

    if violations:
        print("ARCHITECTURE VIOLATIONS DETECTED:")
        for v in violations:
            print(f"  - {v}")
        return 1

    print(f"OK: Verified {len(toml_files)} crates — 5-layer dependency direction enforced.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
