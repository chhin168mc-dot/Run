#!/usr/bin/env python3
"""Stage repository-specific launcher packaging without modifying upstream templates.

The returned directory contains the existing packaging scripts and their private inputs.
Run linux/appimage.sh or macos/package.sh from that directory as usual.
"""
import argparse
import shutil
from pathlib import Path

UPSTREAM = 'nokor-rust/nokor'
FORK = 'arismoko/nokor'

def stage(source: Path, destination: Path, repository: str):
    if repository not in (UPSTREAM, FORK):
        raise ValueError(f'Unsupported launcher repository: {repository}')
    shutil.copytree(source, destination)
    if repository == UPSTREAM:
        return
    replacements = {
        'nokor-launcher': 'nokor-fork-launcher',
        'nokor-fork-launcher.desktop': 'io.github.arismoko.nokorfork.launcher.desktop',
        'dev.nokor.launcher': 'io.github.arismoko.nokorfork.launcher',
        'Nokor.app': 'Nokor Fork Launcher (arismoko).app',
        '<string>Nokor</string>': '<string>Nokor Fork Launcher (arismoko)</string>',
        'Name=Nokor\n': 'Name=Nokor Fork Launcher (arismoko)\n',
        'StartupWMClass=nokor-fork-launcher': 'StartupWMClass=io.github.arismoko.nokorfork.launcher',
    }
    for name in ('linux/appimage.sh', 'linux/nokor-launcher.desktop', 'macos/package.sh', 'macos/Info.plist'):
        path = destination / name
        text = path.read_text()
        for old, new in replacements.items():
            text = text.replace(old, new)
        if name == 'macos/package.sh':
            # Spaces in the fork's bundle name must remain one shell argument.
            text = text.replace('app=$out/Nokor Fork Launcher (arismoko).app', 'app="$out/Nokor Fork Launcher (arismoko).app"')
            text = text.replace('--keepParent Nokor Fork Launcher (arismoko).app', '--keepParent "Nokor Fork Launcher (arismoko).app"')
            text = text.replace('identity=${MACOS_SIGN_IDENTITY:--}', 'identity=-')
            text = text.replace('"title": "Nokor"', '"title": "Nokor Fork Launcher (arismoko)"')
            text = text.replace('"$out/dmg.json" Nokor "$dmg"', '"$out/dmg.json" "Nokor Fork Launcher (arismoko)" "$dmg"')
        path.write_text(text)
    (destination / 'linux/nokor-launcher.desktop').rename(destination / 'linux/io.github.arismoko.nokorfork.launcher.desktop')
    shutil.copyfile(source / 'icons/fork/launcher.ico', destination / 'icons/nokor.ico')
    shutil.copyfile(source / 'icons/fork/launcher.icns', destination / 'icons/nokor.icns')
    for size in (16, 24, 32, 48, 64, 128, 256, 512):
        shutil.copyfile(source / f'icons/fork/{size}.png', destination / f'icons/hicolor/{size}x{size}/apps/nokor.png')
    shutil.copyfile(source / 'icons/fork/launcher.svg', destination / 'icons/hicolor/scalable/apps/nokor.svg')

if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('destination', type=Path)
    parser.add_argument('--repository', default=FORK, choices=(UPSTREAM, FORK))
    args = parser.parse_args()
    stage(Path(__file__).resolve().parents[1] / 'packaging', args.destination, args.repository)
