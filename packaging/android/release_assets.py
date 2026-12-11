#!/usr/bin/env python3
"""Require every architecture APK, then name the release's files.

The built APKs are found by ABI whatever their variant (nokor-0.9.0-<abi>.apk, nokor-preview-<version>-<abi>.apk).
They are published as NokorLauncher-<abi>.apk, and the arm64-v8a one (almost every phone) also as
NokorLauncher.apk; NokorVisuals.zip is made beside them.
"""
import argparse
import shutil
from pathlib import Path

from build_apk import ROOT, TARGETS, zip_folder

APP = "NokorLauncher"


def prepare(folder, version, visuals):
    found = {}
    for abi in TARGETS:
        apks = sorted(p for p in folder.glob(f"nokor*-{abi}.apk") if p.is_file())
        if apks:
            found[abi] = apks[-1]
    missing = [abi for abi in TARGETS if abi not in found]
    if missing:
        raise ValueError("Missing release APKs: " + ", ".join(missing))
    for abi, apk in found.items():
        shutil.copyfile(apk, folder / f"{APP}-{abi}.apk")
    shutil.copyfile(found["arm64-v8a"], folder / f"{APP}.apk")
    zip_folder(visuals, folder / "NokorVisuals.zip")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--version", required=True)
    parser.add_argument("--output", type=Path, default=ROOT / "target/android")
    args = parser.parse_args()
    try:
        prepare(args.output, args.version, ROOT / "packaging/shaderpacks/nokor-visuals")
    except ValueError as error:
        parser.exit(1, str(error) + "\n")
