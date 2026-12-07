#!/usr/bin/env python3
"""Mechanical extraction of launcher identity literals. Run once from repository root."""
from pathlib import Path

REPLACEMENTS = {
    'account.rs': {'"dev.playnokor.launcher"': 'crate::identity::KEYCHAIN_SERVICE'},
    'data_location.rs': {'"nokor-launcher-location"': 'crate::identity::LOCATION_FOLDER'},
    'mac_update.rs': {'"nokor-launcher"': 'crate::identity::EXECUTABLE'},
    'installer.rs': {
        '"NokorLauncher"': 'crate::identity::DISPLAY_NAME',
        '"nokor-launcher.exe"': 'crate::identity::WINDOWS_EXECUTABLE',
        '"Nokor"': 'crate::identity::PUBLISHER',
        '"https://playnokor.dev"': 'crate::identity::ABOUT_URL',
        'r"Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\NokorLauncher"': 'crate::identity::UNINSTALL_KEY',
        'r"Software\\Nokor\\Launcher"': 'crate::identity::INSTALL_KEY',
        '"nokor-launcher-uninstall-"': 'crate::identity::UNINSTALL_PREFIX',
        '"nokor-launcher-setup"': 'crate::identity::SETUP_PREFIX',
        '"IMAGENAME eq nokor-launcher.exe"': 'crate::identity::PROCESS_FILTER',
        '"nokor-launcher.exe."': 'crate::identity::WINDOWS_EXECUTABLE_PREFIX',
        '"nokor-launcher"': 'crate::identity::EXECUTABLE',
        'r"Software\\Nokor"': 'crate::identity::REGISTRY_PARENT',
    },
}
for name, replacements in REPLACEMENTS.items():
    path = Path('launcher/src') / name
    text = path.read_text()
    # Test fixtures are independent inputs, not implementation literals.
    boundary = text.find('#[cfg(test)]')
    if boundary < 0:
        boundary = len(text)
    code, tests = text[:boundary], text[boundary:]
    for old, new in replacements.items():
        assert old in code, (name, old)
        code = code.replace(old, new)
    path.write_text(code + tests)
