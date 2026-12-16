Nokor (chhin168mc-dot/Run) — Copper-Android Single-Tap Right Click, Khmer Font & Inventory Button Update
===========================================================================================================

What is included in Run-Copper-Click.zip:
1. nokor-copper-click.patch
   Apply directly on top of chhin168mc-dot/Run HEAD:
     git apply nokor-copper-click.patch

2. Full modified files (for direct copy/overwrite into your Run checkout):
   - crates/nokor-client-render/src/android_controls.rs
   - crates/nokor-client/src/game/nokor/mobile_controls/mod.rs
   - crates/nokor-client-render/src/khmer_shaper.rs (gui_size = 9.5f32)
   - crates/nokor-client/src/android_control_ui.rs (300ms / 5.0px In-GUI mouse)

Key fixes in this update:
- Inventory (`...`) Button Color & Style:
  * android_controls.rs: Replaced the faded gray `nokor:android-controls/inventory` /
    `ui/joystick_knob` plate (`0.65` opacity) with `draw_inventory_button`, rendering
    `Control::Inventory` using the exact same crisp `theme_button("button")` /
    `gui/sprites/widget/button` (and `button_highlighted` when pressed) + white/shadow
    `...` foreground style as the `N`, `Mouse`, and `Back` UI buttons.
- Khmer Font Size (Smaller & Balanced):
  * khmer_shaper.rs: Lowered `gui_size` from `11.5f32` to `9.5f32` (~5.6px consonant
    body height, sitting cleanly between Minecraft's 5px lowercase and 7px uppercase
    English glyphs so Khmer chat/UI text isn't taller than `<Name>` / `Hi`).
- Instant Single-Tap Right Click (no hold required):
  * mobile_controls/mod.rs: Removed `!held_use && !rocket_boost` so every short tap
    immediately fires Right Click (`state.triggers[0] = 1.`) regardless of held item.
  * android_controls.rs: Raised `RIGHT_CLICK_DELAY` from 150ms to 250ms (`HOLD_DELAY`
    stays 300ms) so quick single taps trigger Right Click reliably.
