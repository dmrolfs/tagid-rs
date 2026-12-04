#!/usr/bin/env python3
# ABOUTME: Checks optional dependencies stay behind their features (validator, thiserror, itertools, tailcall, strum: snowflake;
# ABOUTME: rand 0.9: ulid) and the old validator 0.18/IDNA 0.5 chain is gone. Fails on Cargo errors, never assumes absence.

from pathlib import Path
import re
import subprocess

ROOT = Path(__file__).resolve().parents[1]
# (name, cargo args, snowflake-only deps expected, rand 0.9 expected)
CASES = [
    ("default", [], False, False),
    ("minimal", ["--no-default-features"], False, False),
    ("non-snowflake", ["--no-default-features", "--features", "derive,cuid,ulid,uuid,envelope,functional"], False, True),
    ("lyra", ["--features", "disintegrate,envelope,sqlx,cuid,ulid"], False, True),
    ("snowflake", ["--features", "snowflake"], True, False),
    ("minimal-snowflake", ["--no-default-features", "--features", "snowflake"], True, False),
    ("minimal-ulid", ["--no-default-features", "--features", "ulid"], False, True),
]


def main():
    for name, features, expected, want_rand in CASES:
        result = subprocess.run(
            ["cargo", "tree", "-p", "tagid", "--target", "all",
             "-e", "normal,build", "--prefix", "none", "--format", "{p}", *features],
            cwd=ROOT, capture_output=True, text=True, check=True, timeout=120,
        )
        packages = set(re.findall(r"^([\w-]+) v(\S+)", result.stdout, re.MULTILINE))
        if not any(package == "tagid" for package, _ in packages):
            raise RuntimeError(f"{name}: Cargo did not report tagid")
        for dependency, version_prefix, want in [
            ("validator", "0.21.", expected),
            ("proc-macro-error3", "3.", expected),
            ("validator", "0.18.", False),
            ("idna", "0.5.", False),
            ("proc-macro-error", "1.", False),
        ]:
            present = any(package == dependency and version.startswith(version_prefix)
                          for package, version in packages)
            if present != want:
                raise RuntimeError(f"{name}: expected {dependency} {version_prefix} present={want}")
        # tagid's own optional edges, depth 1: another crate (sqlx, disintegrate, cuid2) may still use them.
        direct = subprocess.run(
            ["cargo", "tree", "-p", "tagid", "--target", "all", "-e", "normal", "--depth", "1",
             "--prefix", "none", "--format", "{p}", *features],
            cwd=ROOT, capture_output=True, text=True, check=True, timeout=120,
        )
        own = set(re.findall(r"^([\w-]+) v(\S+)", direct.stdout, re.MULTILINE))
        for dependency, version_prefix, want in [
            ("thiserror", "2.", expected),
            ("itertools", "0.14.", expected),
            ("tailcall", "1.", expected),
            ("strum", "0.28.", expected),
            ("rand", "0.9.", want_rand),
        ]:
            present = any(package == dependency and version.startswith(version_prefix) for package, version in own)
            if present != want:
                raise RuntimeError(f"{name}: expected tagid's own {dependency} {version_prefix} present={want}")
        print(f"PASS {name}: snowflake deps present={expected}, rand 0.9 present={want_rand}, old chain absent", flush=True)


if __name__ == "__main__":
    main()
