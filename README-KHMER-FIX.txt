Nokor Minecraft Client - Cumulative Khmer, Android Fullscreen, Bedrock Controls & NokorLauncher Bundle
=======================================================================================================

What is fixed in this bundle:
1. Khmer OpenType Shaping & Typography (v2 Crisp & Scaled Fix):
   - Locks ab_glyph PxScale to height_unscaled / units_per_em so Khmer base glyphs,
     subscripts (ជើង), and vowels align 1:1 with rustybuzz GSUB/GPOS positions.
   - Uses Nokor's native text_intensity [v; 4] coverage format and 13.5 GUI px size
     for smooth, crisp Khmer text in Chat, Signs, Books, and Tooltips.
   - Treats U+200B..=U+200D zero-width characters as zero-advance and keeps Khmer
     syllable clusters indivisible on cursor navigation and line wrapping.

2. Android Immersive Fullscreen (Hide Status Bar / Battery / Time / Signal):
   - Updates themes.xml (base, values-v28 shortEdges cutout, values-v31) plus
     NokorActivity.java & DisplayPreferences.java to enforce sticky transient immersive
     fullscreen (WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE) on
     launch, resume, insets changes, and cutout layout updates.

3. Crisp Top 5 Touch Icons & Clean Bedrock Menus:
   - Generates crisp pixel-art sprites for Chat, Debug, and Perspective alongside
     Pause and Settings, and exempts nokor: and gui/bedrock/ sprites from mobile
     atlas downscaling.
   - Hides non-Bedrock menu overlay clutter (Back, LMB, RMB, and ...) unless
     virtual mouse mode is explicitly enabled.

4. NokorLauncher Title Logo:
   - Replaces the classic "MINECRAFT" title banner ("gui/title/minecraft") with a
     transparent-background 3D stone-bevel "NOKOR LAUNCHER" title banner above
     "RUST EDITION".

How to apply to your Run repo (chhin168mc-dot/Run):
Option A (recommended - overwrite all files):
  Copy everything inside Run-fixed-files/ into the root of your Run/ repository,
  replacing existing files.

Option B (git patch if you are on current Run main):
  git apply khmer-support.patch
