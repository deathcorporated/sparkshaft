#!/usr/bin/env python3
"""Stage a Windows executable, game assets, and license texts for NSIS."""
import argparse
from pathlib import Path
import shutil
import struct

cli = argparse.ArgumentParser(description=__doc__)
cli.add_argument("executable", type=Path)
cli.add_argument("stage", type=Path)
args = cli.parse_args()
exe = args.executable.resolve(strict=True)
with exe.open("rb") as f:
    if f.read(2) != b"MZ":
        raise SystemExit("Expected a Windows PE executable.")
    f.seek(0x3c)
    f.seek(struct.unpack("<I", f.read(4))[0])
    if f.read(6) != b"PE\0\0\x64\x86":
        raise SystemExit("Expected a Windows x64 game binary.")
repo = Path(__file__).resolve().parents[1]
stage = args.stage.resolve()
stage.mkdir(parents=True, exist_ok=False)
shutil.copy2(exe, stage / "sparkshaft.exe")
shutil.copytree(repo / "assets", stage / "assets")
for item in [repo / "LICENSE", repo / "NOTICE", *repo.glob("THIRD_PARTY*")]:
    shutil.copy2(item, stage / item.name)
