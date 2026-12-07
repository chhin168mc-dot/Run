#!/usr/bin/env python3
"""Retarget Cargo executable builds without changing engine library selections."""
import re
from pathlib import Path
import sys
from verify_refactor import verify

if '--verify' in sys.argv:
    verify(Path(__file__).resolve(), 'refactor: retarget executable build commands to platform')
    raise SystemExit(0)

root = Path(__file__).resolve().parents[2]
# Root documentation also contains developer build commands.
for p in [root / 'AGENTS.md']:
    s = p.read_text()
    p.write_text('\n'.join(re.sub(r'-p nokor-client(?![\w-])', '-p nokor-game', line) if 'cargo build' in line or 'cargo run' in line else line for line in s.split('\n')))
for base in ['tools', '.github', 'docs', 'packaging', 'xtask']:
    for p in (root / base).rglob('*'):
        if not p.is_file() or 'refactors' in p.parts:
            continue
        try:
            s = p.read_text()
        except UnicodeError:
            continue
        # Python argument lists containing an explicit binary selection.
        def rewrite(m):
            text = m.group()
            if re.search(r"['\"]build['\"]", text) and '--example' not in text and '--lib' not in text:
                text = re.sub(r"(['\"]-p['\"]\s*,\s*['\"])nokor-client(['\"])", r'\1nokor-game\2', text)
            return text
        new = re.sub(r'\[[^\[\]]*\]', rewrite, s)
        # Shell build lines; retain library checks/tests.
        new = new.replace('the game with `-p nokor-client`', 'the game with `-p nokor-game`')
        new = re.sub(r'(?m)^(  -p )nokor-client(?![\w-])', r'\1nokor-game', new)
        new = '\n'.join(re.sub(r'-p nokor-client(?![\w-])', '-p nokor-game', line) if 'cargo build' in line and '--example' not in line and '--lib' not in line else line for line in new.split('\n'))
        if new != s:
            p.write_text(new)
