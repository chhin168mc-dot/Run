Nokor (chhin168mc-dot/Run) - Inventory UI & Copper-Android Touch Patch
======================================================================

This archive is built against chhin168mc-dot/Run HEAD (6587577) and fixes:
1. Inventory / Creative / Container Background Color & Full-Screen Coverage:
   - Replaces flat translucent rgba(16, 16, 16, 160) with Minecraft Java's
     edge-to-edge dark gradient (0xC0101010 -> 0xD0101010).
   - Adds HudBatch::full_screen_rect() + HudArea area_origin tracking so the
     dimmed background covers 100% of the screen behind safe-area margins
     with no bright un-dimmed strips along the left/right/top/bottom edges.
2. Already merged in Run HEAD (also included in full files below):
   - Instant single-tap Right Click (<250ms, no hold required)
   - Khmer bitmap/TrueType scale gui_size = 9.5f32
   - Crisp widget/button style for the Inventory (...) touch button
   - In-GUI Virtual Mouse 300ms hold / 5.0px threshold

Included files:
  - nokor-copper-click.patch
  - README-COPPER-CLICK.txt
  - crates/nokor-client-render/src/hud.rs
  - crates/nokor-client/src/game/interface/hud_room.rs
  - crates/nokor-client/src/game/interface/screen_backgrounds.rs
  - crates/nokor-client-render/src/android_controls.rs
  - crates/nokor-client-render/src/khmer_shaper.rs
  - crates/nokor-client/src/android_control_ui.rs
  - crates/nokor-client/src/game/nokor/mobile_controls/mod.rs

How to apply to Run/:
  Option A (recommended):
    git apply --check nokor-copper-click.patch && git apply nokor-copper-click.patch
  Option B:
    Extract this ZIP into the root of your Run/ repository, overwriting crates/.
