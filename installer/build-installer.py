#!/usr/bin/env python3
"""Build a self-contained per-user NSIS installer from a staged game folder."""
import argparse
from pathlib import Path, PureWindowsPath
import re
import subprocess
import tempfile

cli = argparse.ArgumentParser(description=__doc__)
cli.add_argument("payload", type=Path)
cli.add_argument("output", type=Path)
cli.add_argument("--makensis", default="makensis")
args = cli.parse_args()
payload = args.payload.resolve(strict=True)
output = args.output.resolve()
files = sorted(p.relative_to(payload) for p in payload.rglob("*") if p.is_file())
if any(not (payload / p).is_file() for p in ("sparkshaft.exe", "LICENSE", "assets/intro/film.svf")):
    raise SystemExit("Payload lacks the game, license or intro.")
allowed = re.compile(r"[A-Za-z0-9._ -]+")
for p in files:
    if (payload / p).is_symlink() or any(not allowed.fullmatch(part) for part in p.parts):
        raise SystemExit(f"Unexpected payload path: {p}")
    if p.name.lower() == "uninstall.exe":
        raise SystemExit("Unexpected uninstaller in payload.")

installation = []
uninstallation = []
last = None
directories = set()
for p in files:
    rel = str(PureWindowsPath(p.as_posix()))
    parent = "" if p.parent == Path(".") else "\\" + str(PureWindowsPath(p.parent.as_posix()))
    if parent != last:
        installation.append(f'  SetOutPath "$INSTDIR{parent}"')
        last = parent
    installation.append(f'  File "${{PAYLOAD}}/{p.as_posix()}"')
    uninstallation.append(f'  Delete "$INSTDIR\\{rel}"')
    directories.update(d for d in p.parents if d != Path("."))
for d in sorted(directories, key=lambda x: (-len(x.parts), x.as_posix())):
    uninstallation.append('  RMDir "$INSTDIR\\' + str(PureWindowsPath(d.as_posix())) + '"')

with tempfile.TemporaryDirectory(prefix="sparkshaft-nsis-") as work:
    manifest = Path(work)
    (manifest / "install-files.nsh").write_text("\n".join(installation) + "\n", encoding="utf-8")
    (manifest / "uninstall-files.nsh").write_text("\n".join(uninstallation) + "\n", encoding="utf-8")
    output.parent.mkdir(exist_ok=True, parents=True)
    arg_prefix = "/" if __import__("os").name == "nt" else "-"
    subprocess.run(
        [
            args.makensis,
            f"{arg_prefix}DPAYLOAD={payload}",
            f"{arg_prefix}DSETUP_FILE={output}",
            f"{arg_prefix}DMANIFEST_DIR={manifest}",
            str(Path(__file__).with_name("sparkshaft.nsi").resolve()),
        ],
        check=True,
    )
