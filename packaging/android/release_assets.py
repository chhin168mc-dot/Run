#!/usr/bin/env python3
"""Require the arm64-v8a APK and name the single-APK release asset.

The built APKs are found by ABI whatever their variant (nokor-0.9.0-<abi>.apk, nokor-preview-<version>-<abi>.apk).
The build publishes one arm64-v8a APK as NokorLauncher.apk, plus NokorVisuals.zip.
"""
import argparse
import shutil
from pathlib import Path

from build_apk import ROOT, TARGETS, zip_folder

APP = "NokorLauncher"


def prepare(folder, version, visuals):
    apks = sorted(p for p in folder.glob("nokor*-arm64-v8a.apk") if p.is_file())
    if not apks:
        raise ValueError("Missing release APK: arm64-v8a")
    shutil.copyfile(apks[-1], folder / f"{APP}.apk")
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
