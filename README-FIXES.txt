Nokor (chhin168mc-dot/Run) - Fixed Files & Optimization Bundle
=============================================================

This archive contains all 14 modified source/config files with every verified
bug fix and performance optimization already applied, plus `nokor-run-fixes.patch`.

How to apply:
Option 1 (Copy fixed files directly over your Run/ checkout):
  Copy the contents of `Run-fixed-files/` into the root of your `Run/` repository.

Option 2 (Apply via Git):
  git apply --check nokor-run-fixes.patch
  git apply nokor-run-fixes.patch

Included fixes:
  1. [OPTIMIZATION] launcher/src/sky.rs - Upgrade Launcher Sky with smooth Minecraft parallax horizon & firefly motes
  2. [CRITICAL] .github/workflows/native-mods.yml - Broken bundle & build script paths in native-mods CI workflow
  3. [CRITICAL] tools/shm-scene/Cargo.toml - Hardcoded local machine paths in tools/shm-scene/Cargo.toml
  4. [HIGH] packaging/android/build_apk.py & native_build.sh - APK VERSION_NAME typo ('NokorUItra_6') & non-portable sed -i
  5. [HIGH] .github/scripts/board-sync.js & roadmap-progress.js - Stale hardcoded upstream owner ('arismoko/nokor') in GitHub scripts
  6. [CRITICAL] crates/nokor-protocol/src/buf.rs - Integer multiplication overflow in fixed_longs() + ASCII fast-path in string()
  7. [HIGH] crates/nokor-world/src/conditions.rs - Prevent cascading panics from Mutex poisoning in LoadConditions
  8. [OPTIMIZATION] crates/nokor-core/src/geometry/shape.rs & nokor-world/src/level/data.rs - Replace O(N*S) linear shape scan with O(1) identity HashMap at startup
  9. [OPTIMIZATION] crates/nokor-client-render/src/mesher/sides.rs - O(1) bucket LUT + O(N) counting-sort scatter for solid chunk meshes
  10. [OPTIMIZATION] crates/nokor-world/src/environment_system.rs - Replace O(N^2) Vec::contains deduplication with HashSet in environment layers
  11. [OPTIMIZATION] crates/nokor-client-render/src/light.rs - Switch LightTables setup maps from SipHash HashMap to FxHashMap
  12. [OPTIMIZATION] crates/nokor-world/src/datafix/items.rs - Pre-allocate output Vec & use integer math in java_hash_order
