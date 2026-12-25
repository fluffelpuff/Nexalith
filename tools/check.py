#!/usr/bin/env python3
"""Compile NX++, verify NXBF and run its tests in Nexa's embedded VM."""

import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--nexa-source", type=Path, default=os.environ.get("NEXA_SOURCE"))
    parser.add_argument("--format", action="store_true", help="Apply Nexa's source formatter")
    parser.add_argument("--target-dir", type=Path)
    args = parser.parse_args()
    if args.nexa_source is None:
        parser.error("set --nexa-source or NEXA_SOURCE to the released Nexa source folder")
    source = Path(args.nexa_source).resolve()
    for required in ("Cargo.toml", "Cargo.lock", "crates/nexa-compiler/Cargo.toml"):
        if not (source / required).is_file():
            parser.error(f"Nexa source file missing: {source / required}")
    root = Path(__file__).resolve().parents[1]
    target = args.target_dir or Path(tempfile.gettempdir()) / "nexalith-source-check-target"
    with tempfile.TemporaryDirectory(prefix="nexalith-check-") as temporary:
        crate = Path(temporary)
        (crate / "src").mkdir()
        manifest = (
            '[package]\nname = "nexalith-check"\nversion = "0.1.0"\nedition = "2021"\n'
            '[dependencies]\n'
            f'nexa = {{ package = "nexa-core", path = {json.dumps(str(source))} }}\n'
            f'nexa-compiler = {{ path = {json.dumps(str(source / "crates/nexa-compiler"))} }}\n'
        )
        (crate / "Cargo.toml").write_text(manifest)
        shutil.copyfile(source / "Cargo.lock", crate / "Cargo.lock")
        shutil.copyfile(root / "tools/checker.rs", crate / "src/main.rs")
        command = [
            "cargo", "run", "--offline", "--quiet", "--manifest-path", str(crate / "Cargo.toml"),
            "--target-dir", str(target.resolve()), "--", str(root),
        ]
        if args.format:
            command.append("--format")
        # Nexa's toolchain and source pairing checks run from its own source folder.
        result = subprocess.run(command, cwd=source, check=False)
        if result.returncode:
            raise SystemExit(result.returncode)


if __name__ == "__main__":
    main()
