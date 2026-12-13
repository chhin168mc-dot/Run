Nokor (Run) — Sheep Undercoat & Android Fullscreen/Status-Bar Fix
==================================================================

Base commit: a254c76

Included Changes:
1. Sheep Model & Head Wool Fix (100% Vanilla Minecraft 26.3 parity)
   - crates/nokor-client/src/mobs/model.rs:
     Added Part::inflate(amount) so 6-face baked cuboids expand uniformly outward
     from their center (matching CubeDeformation) with watertight corners and exact
     axis-aligned normals preserved for GPU skinning.
   - crates/nokor-client/src/mobs.rs:
     Applied part.inflate(0.02) and part.set_cull_back() to minecraft:sheep#wool_undercoat,
     eliminating coplanar Z-fighting and backface bleed on dyed sheep head/neck/legs/body.
   - crates/nokor-client/src/mobs/render.rs:
     Added baby sheep texture fallback ("entity/sheep/sheep_baby" -> "entity/sheep/sheep")
     and unit regression assertions verifying wool_undercoat head vertices sit outside main.

2. Android Immersive Fullscreen & Top-Edge HUD Overlap Fix
   - packaging/android/java/io/github/juanluci/nokor/NokorActivity.java:
     Stopped mixing deprecated FLAG_FULLSCREEN with setDecorFitsSystemWindows(false) on API 30+,
     switched cutout mode to LAYOUT_IN_DISPLAY_CUTOUT_MODE_ALWAYS on API 30+, added
     onAttachedToWindow(), and added delayed ColorOS/OEM bar re-hide callbacks when IME is closed.
   - packaging/android/java/io/github/juanluci/nokor/DisplayPreferences.java:
     Measured visible system bars (statusBars | navigationBars on API 30+, system window insets
     on older APIs) separately from DisplayCutout cropping, reporting max(cutoutSafe, visibleBars)
     to Rust so visible OEM status bars push buttons/HUD clear without unwanted window cropping.
   - crates/nokor-client/src/game/interface/hud_room.rs:
     Added android_os_insets() converting native safe_insets() into clamped GUI coordinates and
     merging them via max_insets() into menu_margins, button_safe_insets, and hud_safe_insets
     so Mouse*, Back, Keys, LMB, RMB, ..., and menus never overlap the status bar or notch.

How to apply:
  git apply nokor-sheep-fullscreen-fix.patch
Or copy the modified files from Run-fixed-files/ into your Nokor repository root.
