Nokor (chhin168mc-dot/Run) - Copper-Android Click, Right-Click & Khmer Font Size Fix
====================================================================================

1. Copper-Android Screen Click & Right-Click:
   - crates/nokor-client-render/src/android_controls.rs
     * RIGHT_CLICK_DELAY = 150ms (RightClickGesture): short still tap (< 150ms) fires Right Click (Use / Place block).
     * HOLD_DELAY = 300ms (LeftClickGesture / PREF_LONGPRESS_TRIGGER): holding still >= 300ms locks Left Click (Attack / Mine), and keeps holding even while dragging camera until release.
     * 150ms..300ms guard band (dead-zone) prevents accidental stray taps.
   - crates/nokor-client/src/android_control_ui.rs
     * Virtual Mouse (`relative_touch` / `relative_click`) long-press Right Click aligned to 300ms (from 500ms) and stillness threshold aligned to 5.0 GUI px (from 3.0).
   - crates/nokor-client/src/game/nokor/mobile_controls/mod.rs
     * Clears touch state on menu->world transition (`self.mobile.controls.clear()`), matching Copper-Android's `mEventTransitioned` guard.
     * In Crosshair mode, short tap (< 150ms) consistently triggers Right Click (`triggers[0] = 1.0`).

2. Balanced Khmer Font Size (`khmer_shaper.rs`):
   - crates/nokor-client-render/src/khmer_shaper.rs
     * Adjusts `gui_size` from `13.5` to `11.5` GUI px (~6.2px consonant body height), matching Minecraft's English bitmap font (5px lowercase / 7px uppercase) — readable subscripts without looking oversized.

How to apply:
- Option A (Git Patch):
  git apply --check nokor-copper-click.patch && git apply nokor-copper-click.patch
- Option B (Overwrite files directly):
  Copy the `crates/` directory from this zip into the root of your `Run/` checkout.
