Nokor (chhin168mc-dot/Run) - Khmer Script Support Bundle
=======================================================

Fixes Khmer text rendering (`ខ្ ែរ` -> `ខ្មែរ`), OpenType GSUB/GPOS subscript &
vowel shaping (`rustybuzz` + Noto Sans Khmer), cluster-safe line wrapping, and
grapheme-cluster cursor/Delete handling.

Option 1 (Copy fixed files directly into your Run/ checkout):
  Copy everything inside `Run-fixed-files/` into the root of your `Run/` repo.
  (Includes `NotoSansKhmer-Regular.ttf` in `crates/nokor-client/assets/nokor/font/`.)

Option 2 (Apply the unified Git patch + copy font asset):
  1. Copy `Run-fixed-files/crates/nokor-client/assets/nokor/font/NotoSansKhmer-Regular.ttf`
     into `crates/nokor-client/assets/nokor/font/NotoSansKhmer-Regular.ttf`
  2. Run:
       git apply --check khmer-support.patch
       git apply khmer-support.patch

Verify build & tests:
  cargo test -p nokor-client-render khmer
