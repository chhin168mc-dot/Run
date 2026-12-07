#!/bin/sh
# Called inside rust:alpine3.22 by game-build.yml, without release credentials.
set -eu

apk add --no-cache build-base pkgconf linux-headers alsa-lib-dev eudev-dev python3 git bash
git config --global --add safe.directory /work
# Match the shared release/SDK pin, not the image's bundled Rust or the moving stable channel.
bash tools/ci/rustup_install.sh --profile minimal --component llvm-tools
export RUSTUP_TOOLCHAIN="$(cat tools/ci/rust-version)"

# Static musl cannot dlopen the graphics/window libraries. Keep audio and controllers,
# and link against Alpine's native libraries rather than Ubuntu's glibc libraries.
export RUSTFLAGS='-C target-feature=-crt-static'
target=x86_64-unknown-linux-musl
bin="target/$target/release"
cargo build --release --locked --target "$target" \
  -p nokor-official --bin nokor-official -p nokor-client-lib --bin nokor-ctl \
  -p nokor-prepare --bin nokor-prepare -p nokor-server --bin nokor-server
# The official game (nokor-client's with Nokor's own parts, docs/layers.md) is what players
# get, under the game's name.
cp -f "$bin/nokor-official" "$bin/nokor-client"

set -- "$bin/nokor-client" "$bin/nokor-ctl" "$bin/nokor-prepare" "$bin/nokor-server"
python3 tools/check_imports.py --musl "$@"
python3 tools/check_cpu_baseline.py "$@"

# Even --help must never touch real player data.
export NOKOR_HOME="$(mktemp -d)"
export NOKOR_LAUNCHER_HOME="$(mktemp -d)"
export XDG_DATA_HOME="$(mktemp -d)"
export XDG_CONFIG_HOME="$(mktemp -d)"
export NOKOR_LAUNCHER_NO_SELF_UPDATE=1 NOKOR_NO_AUDIO=1
"$bin/nokor-client" --help > "$NOKOR_HOME/client-help"
grep -q -- '--resources' "$NOKOR_HOME/client-help"
"$bin/nokor-ctl" --help > /dev/null
"$bin/nokor-prepare" --help > "$NOKOR_HOME/prepare-help"
grep -q -- '--minecraft-dir' "$NOKOR_HOME/prepare-help"
for binary in nokor-prepare nokor-server; do
  test "$("$bin/$binary" --version)" = "$binary $NOKOR_VERSION"
done

cargo run --locked --target "$target" -p xtask -- package \
  "$bin/nokor-client" dist/nokor-linux-musl-x86_64
tar -C dist -czf dist/nokor-linux-musl-x86_64.tar.gz nokor-linux-musl-x86_64
