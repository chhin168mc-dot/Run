#!/usr/bin/env python3
"""Mechanical repository-selection adaptation of the original launcher workflow."""
from pathlib import Path
p = Path('.github/workflows/launcher.yml')
s = p.read_text()
start = s.index('      matrix:\n')
end = s.index('    runs-on:', start)
s = s[:start] + '      matrix: ${{ fromJSON(needs.decide.outputs.matrix) }}\n' + s[end:]
s = s.replace('  NOKOR_TELEMETRY_URL: "off"', '''  NOKOR_TELEMETRY_URL: "off"
  NOKOR_LAUNCHER_REPOSITORY: ${{ github.repository }}
  LAUNCHER_PREFIX: ${{ github.repository == 'arismoko/nokor' && 'nokor-fork-launcher' || 'nokor-launcher' }}
  LAUNCHER_INSTALL_FOLDER: ${{ github.repository == 'arismoko/nokor' && 'Nokor Fork Launcher (arismoko)' || 'NokorLauncher' }}
  LAUNCHER_PACKAGING: ${{ github.repository == 'arismoko/nokor' && '../.local/fork-launcher-packaging' || '../packaging' }}''')
s = s.replace('      release: ${{ steps.decide.outputs.release }}', '      matrix: ${{ steps.matrix.outputs.matrix }}\n      release: ${{ steps.decide.outputs.release }}')
s = s.replace('      - id: mode', '      - id: matrix\n        run: echo "matrix=$(python3 tools/launcher_build_matrix.py)" >> "$GITHUB_OUTPUT"\n      - id: mode', 1)
s = s.replace("(vars.MAC_RUNNER || 'ludovics-mac-mini')", "(github.repository == 'arismoko/nokor' && 'macos-latest' || vars.MAC_RUNNER || 'ludovics-mac-mini')")
anchor = '      - name: Only system libraries'
# Rename only the fork artifact; upstream Cargo and packaging names remain identical.
step = '''      - name: Stage repository-selected packaging and executable
        run: |
          if [[ "$NOKOR_LAUNCHER_REPOSITORY" == arismoko/nokor ]]; then
            python3 ../tools/stage_launcher_packaging.py "$LAUNCHER_PACKAGING" --repository "$NOKOR_LAUNCHER_REPOSITORY"
          fi
'''
# The DLL and version smoke need the final executable name, so stage before them.
pos = s.index('      - name:', s.index('      - run: cargo build'))
s = s[:pos] + step + '''      - name: Name the fork executable
        if: github.repository == 'arismoko/nokor'
        run: mv "$BIN/nokor-launcher${{ runner.os == 'Windows' && '.exe' || '' }}" "$BIN/${{ matrix.binary }}"
''' + s[pos:]
s = s.replace('"nokor-launcher $expected"', '"$LAUNCHER_PREFIX $expected"').replace('::error::expected nokor-launcher $expected', '::error::expected $LAUNCHER_PREFIX $expected')
s = s.replace('$RUNNER_TEMP/nokor-launcher-setup.exe', '$RUNNER_TEMP/$LAUNCHER_PREFIX-setup.exe')
s = s.replace('$setup/NokorLauncher/nokor-launcher.exe', '$setup/$LAUNCHER_INSTALL_FOLDER/$LAUNCHER_PREFIX.exe')
s = s.replace('../packaging/macos/package.sh', '"$LAUNCHER_PACKAGING/macos/package.sh"').replace('../packaging/linux/appimage.sh', '"$LAUNCHER_PACKAGING/linux/appimage.sh"')
s = s.replace('pattern: nokor-launcher-*', 'pattern: "*launcher-*"')
s = s.replace('dist/nokor-launcher-*', 'dist/"$LAUNCHER_PREFIX"-*')
s = s.replace('for file in nokor-launcher-windows-arm64.zip nokor-launcher-setup-arm64.exe;', 'for file in "$LAUNCHER_PREFIX-windows-arm64.zip" "$LAUNCHER_PREFIX-setup-arm64.exe";')
# Every launcher invocation, including tests, gets isolated OS integration locations.
s = s.replace('      # Every test target', '''      - name: Isolate launcher OS integration
        run: |
          for name in NOKOR_HOME NOKOR_LAUNCHER_HOME XDG_DATA_HOME XDG_CONFIG_HOME NOKOR_LAUNCHER_TRASH NOKOR_LAUNCHER_CLIPBOARD NOKOR_LAUNCHER_DESKTOP; do
            path="${RUNNER_TEMP//\\\\//}/launcher-isolation/$name"
            mkdir -p "$path"
            echo "$name=$path" >> "$GITHUB_ENV"
          done
          echo "NOKOR_LAUNCHER_NO_SELF_UPDATE=1" >> "$GITHUB_ENV"
          echo "NOKOR_NO_AUDIO=1" >> "$GITHUB_ENV"
      # Every test target''')
p.write_text(s)
