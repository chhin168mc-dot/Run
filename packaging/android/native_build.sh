#!/usr/bin/env bash
# Nokor with native mods (docs/nokor-native-mods.md): the mods' nokor-mixins bundles
# applied to Nokor's source, built as a release is (build_apk.py, the fast profile). Runs on
# the build VM and on GitHub's runners (.github/workflows/native-mods.yml).
#
#   native_build.sh SOURCE OUT BUNDLE...
#
# SOURCE is a Nokor checkout at the commit to build, only read (git archive). Each BUNDLE is a
# folder holding a nokor-mixin.toml. OUT gets libnokor_android.so (stripped), the APK with the
# mods in, and build.json: the key, the version, the commit, the mods (each with the Android
# permissions its source shows it needs, native_mod_permissions.py), all those permissions, and
# the library's SHA-256.
#
# NATIVE_CACHE (default ~/.cache/nokor-native) keeps nokor-mixins and the build folder with
# its target between builds: a file a build leaves as it was keeps its time, so Cargo recompiles
# only the crates the mods change. PROFILE defaults to fast, a release's.
# ABI selects the Android architecture (default arm64-v8a); VARIANT can be --preview or --dev.
set -euo pipefail

MIXINS_GIT=https://github.com/nokor-rust/nokor-mixins
# Nokor's launcher's (launcher/src/native_mods.rs, MIXINS_REV).
MIXINS_REV=5a64af938ec86b00d53d16a408aabc0038fb3e57

fail() { echo "native_build: $*" >&2; exit 1; }
[ $# -ge 3 ] || fail "usage: native_build.sh SOURCE OUT BUNDLE..."
source=$(cd "$1" && pwd)
mkdir -p "$2"
out=$(cd "$2" && pwd)
shift 2
cache=${NATIVE_CACHE:-$HOME/.cache/nokor-native}
profile=${PROFILE:-fast}
abi=${ABI:-arm64-v8a}
case "$abi" in
  arm64-v8a|armeabi-v7a|x86|x86_64) ;;
  *) fail "unsupported Android ABI: $abi" ;;
esac
variant=${VARIANT:-}
case "$variant" in
  ''|--preview|--dev) ;;
  *) fail "unsupported APK variant: $variant" ;;
esac
mkdir -p "$cache"

tools=$cache/mixins-${MIXINS_REV:0:12}
if [ ! -x "$tools/bin/nokor-mixins" ]; then
  cargo install --locked --git "$MIXINS_GIT" --rev "$MIXINS_REV" --root "$tools" nokor-mixins-cli
fi

commit=$(git -C "$source" rev-parse HEAD)
# nokor-mod-host's build script names the game build by `git rev-parse HEAD` unless this says it:
# the build folder below is a copy without the repository.
export NOKOR_GAME_BUILD_ID=$commit
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# The source as committed, without links (nokor-mixins refuses them and nothing needs them).
mkdir "$work/source"
git -C "$source" archive --format=tar HEAD | tar -x -C "$work/source"
find "$work/source" -type l -delete
echo "$commit" > "$work/source/.nokor-revision"

# The game module is compiled by two crates (nokor-client's binary, and nokor-android from
# android_lib.rs), and nokor-mixins refuses a module destination it reaches under two names:
# while it plans, nokor-android's library is an empty file. The lockfile stays as it is
# (nokor-mixins reads the workspace --locked --offline).
manifest=crates/nokor-android/Cargo.toml
lib_line='path = "../nokor-client/src/android_lib.rs"'
grep -qxF "$lib_line" "$work/source/$manifest" || fail "$manifest no longer has: $lib_line"
sed -i.bak "s|^path = \"../nokor-client/src/android_lib.rs\"\$|path = \"plan-stub.rs\"|" \
  "$work/source/$manifest"
rm -f "$work/source/$manifest.bak"
: > "$work/source/crates/nokor-android/plan-stub.rs"
# nokor-mixins does not look under a file with a conditional attribute of its own, and the game
# module hangs from this one. The attribute does nothing on Android.
lib_attr='#![cfg_attr(not(target_os = "android"), forbid(unsafe_code))]'
grep -qxF "$lib_attr" "$work/source/crates/nokor-client/src/lib.rs" \
  || fail "crates/nokor-client/src/lib.rs no longer has: $lib_attr"
grep -vxF "$lib_attr" "$work/source/crates/nokor-client/src/lib.rs" > "$work/lib.rs"
cp "$work/lib.rs" "$work/source/crates/nokor-client/src/lib.rs"

# Nokor declares the game's modules in files its build script writes (`include!` of OUT_DIR),
# which nokor-mixins cannot follow: they are written out as plain module lines in this copy
# first, as Nokor's launcher does (nokor-materialize, crates/nokor-mod-api-gen). Before the
# mods are adapted: native_mod_adapt.py finds where things went in the module tree it leaves.
cargo fetch --locked --manifest-path "$work/source/Cargo.toml" > /dev/null
CARGO_TARGET_DIR=$cache/materialize-target cargo run --quiet --locked --offline \
  --manifest-path "$work/source/Cargo.toml" -p nokor-mod-api-gen --bin nokor-materialize \
  -- "$work/source"
# What nokor-mixins refuses in the fork's source, made readable in this copy (native_mixins_source.py): modules
# named through a parent folder (`#[path = "../x.rs"]`) move next to their module, and the prebuilt game's
# `#[replaceable]` markers (an attribute macro that changes nothing) go.
python3 "$source/packaging/android/native_mixins_source.py" "$work/source"

# The bundles, each pinned to the commit built here when it pins one (Nokor's commits are not
# Nokor's; a mod that calls what Nokor changed fails in the compiler).
mkdir "$work/mods"
for bundle in "$@"; do
  [ -f "$bundle/nokor-mixin.toml" ] || fail "$bundle has no nokor-mixin.toml"
  copy=$work/mods/$(basename "$bundle")
  [ ! -e "$copy" ] || fail "two bundles named $(basename "$bundle")"
  cp -r "$bundle" "$copy"
  sed -i -E "s|^nokor_revision = \"[0-9a-f]*\"|nokor_revision = \"$commit\"|" \
    "$copy/nokor-mixin.toml"
done
python3 "$source/packaging/android/native_mod_adapt.py" "$work/source" "$work/mods"

# What went in names the build: the commit, the profile, nokor-mixins, every bundle file.
key=$(
  {
    echo "$commit $profile $abi $variant $MIXINS_REV"
    (cd "$work/mods" && find . -type f -print0 | sort -z | xargs -0 sha256sum)
  } | sha256sum | cut -c1-16
)
echo "native_build: build $key of $commit with $(ls "$work/mods" | tr '\n' ' ')"

"$tools/bin/nokor-mixins" apply --workspace "$work/source" --mods "$work/mods" \
  --out "$work/stage"

# Into the build folder: a file whose bytes changed gets the time of now (no -t), one that did not
# keeps its time, so Cargo recompiles what changed even when the commit is older than the last
# build. nokor-android's manifest goes back to building android_lib.rs.
build=$cache/build-$abi
mkdir -p "$build"
rsync -r --checksum --delete --exclude /target/ --exclude "/$manifest" \
  --exclude /crates/nokor-android/plan-stub.rs --exclude /native-hooks.json "$work/stage/" "$build/"
git -C "$source" show "HEAD:$manifest" > "$work/manifest"
cmp -s "$work/manifest" "$build/$manifest" || cp "$work/manifest" "$build/$manifest"

rm -f "$build"/target/android/nokor-*.apk
# NATIVE_LIBRARY_ONLY: the library is all the game downloads, and the APK takes time to make.
(cd "$build" && python3 packaging/android/build_apk.py --abi "$abi" --profile "$profile" $variant \
  ${NATIVE_LIBRARY_ONLY:+--library-only})

library=$build/target/android/libnokor_android.so
cp "$library" "$out/libnokor_android.so"
[ -n "${NATIVE_LIBRARY_ONLY:-}" ] || cp "$build"/target/android/nokor-*-"$abi".apk "$out/"
python3 - "$build" "$work/mods" "$out" "$key" "$commit" "$profile" "$MIXINS_REV" "$abi" <<'EOF'
import hashlib, json, pathlib, re, sys, tomllib
build, mods, out, key, commit, profile, mixins, abi = sys.argv[1:]
sys.path.insert(0, str(pathlib.Path(build) / "packaging/android"))
from native_mod_permissions import needs
version = re.search(r'^VERSION_NAME = "([^"]+)"',
                    (pathlib.Path(build) / "packaging/android/build_apk.py").read_text(),
                    re.M).group(1)
library = pathlib.Path(out) / "libnokor_android.so"
listed = []
for folder in sorted(pathlib.Path(mods).iterdir()):
    mod = tomllib.loads((folder / "nokor-mixin.toml").read_text())["mod"]
    entry = {"id": mod["id"], "version": mod["version"]}
    # What the player is asked for when the build runs (NokorActivity): the mod is not changed.
    wanted = needs(folder)
    if wanted:
        entry["permissions"] = wanted
        print(f"native_build: {mod['id']} needs {', '.join(wanted)}", file=sys.stderr)
    listed.append(entry)
json.dump({
    "key": key,
    "version": version,
    "commit": commit,
    "profile": profile,
    "abi": abi,
    "mixins": mixins,
    "mods": listed,
    "permissions": sorted({p for m in listed for p in m.get("permissions", [])}),
    "sha256": hashlib.sha256(library.read_bytes()).hexdigest(),
    "size": library.stat().st_size,
}, open(pathlib.Path(out) / "build.json", "w"), indent=2)
EOF
cat "$out/build.json"
