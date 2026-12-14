Nokor (Run) — 100% Vanilla Minecraft 26.3 Sheep Fix
=====================================================
Source Repository: https://github.com/chhin168mc-dot/Run.git

Summary of Fixes (កែសម្រួល mob ចៀម 100% Vanilla & គ្មានគ្លិច):
1. crates/nokor-client/src/mobs.rs
   - Increased `minecraft:sheep#wool_undercoat` cuboid inflation from 0.02 to 0.06
     model units (0.00375 blocks) while keeping `set_cull_back()`.
   - Eliminates coplanar Z-fighting and colored pixel flicker on dyed/jeb_/sheared
     sheep heads, necks, legs, and bodies across Android GLES/Vulkan depth buffers
     and shader packs (`pack_entities`).

2. crates/nokor-client/src/mobs/render.rs
   - Fixed corrupted baby sheep UV mapping: removed the partial texture-only fallback
     that mapped adult `entity/sheep/sheep` (64x32) onto 26.3 `sheep_baby#main`.
   - Added atomic adult fallback when a pack omits `entity/sheep/sheep_baby` or
     `entity/sheep/sheep_wool_baby`: swaps BOTH model and texture together
     (`sheep#main` + `entity/sheep/sheep`, `sheep#wool` + `entity/sheep/sheep_wool`)
     with exact 0.5x baby scaling pivoted at the feet (y = 1.501), while keeping
     100% vanilla MC 26.3 `sheep_baby` models & textures untouched whenever present.
   - Added fallback textures to `drawn_textures()` for OptiFine/ETF variant support
     and added unit tests for `baby_sheep_fallback_scale()` and 0.06 undercoat clearance.

3. crates/nokor-client/src/mobs/cem.rs
   - Registered `("sheep_wool_undercoat", "sheep#wool_undercoat")` in `LAYERS`,
     added `"sheep_wool_undercoat"` to quadruped OptiFine bone mapping (`leg1..leg4`),
     and enabled `set_cull_back()` when building custom `sheep_wool_undercoat.jem`.

How to Apply:
  git apply nokor-sheep-vanilla-fix.patch

Or copy the modified `crates/nokor-client/src/...` files directly into your Run repository root.
