"""Crate renames must not rename player data paths or the separate registry repo."""
from contextlib import redirect_stdout
import importlib.util
import io
from pathlib import Path
import shutil
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location("rename_crate", Path(__file__).resolve().parents[1] / "tools/rename_crate.py")
rename = importlib.util.module_from_spec(spec)
spec.loader.exec_module(rename)


class RenameCrateTests(unittest.TestCase):
    def test_manifest_and_crate_paths_change_without_touching_player_paths(self):
        source = '''[package]
name = "nokor-mods"
[dependencies]
nokor-mods = { path = "../nokor-mods" }
[dev-dependencies.nokor-mods]
path = "../crates/nokor-mods"
# Put files in nokor-mods/ and enable them in nokor-mods.txt.
'''
        expected = '''[package]
name = "nokor-mod-package"
[dependencies]
nokor-mod-package = { path = "../nokor-mod-package" }
[dev-dependencies.nokor-mod-package]
path = "../crates/nokor-mod-package"
# Put files in nokor-mods/ and enable them in nokor-mods.txt.
'''
        self.assertEqual(rename.rewrite("crates/nokor-mods/Cargo.toml", source), expected)
        self.assertEqual(rename.destination("crates/nokor-mods/tests/file.hmod"),
                         "crates/nokor-mod-package/tests/file.hmod")
        self.assertEqual(rename.destination("crates/nokor-mods-other/src/lib.rs"),
                         "crates/nokor-mods-other/src/lib.rs")
        self.assertEqual(rename.rewrite("crates/nokor-mod-registry/tests/submit.rs", '../nokor-mods/tests/index'),
                         '../nokor-mod-package/tests/index')

    def test_rust_library_identifiers_and_link_arguments_change(self):
        source = '''use nokor_mods::{Content, Side};
mod nokor_mods { fn fixture() {} }
let link = "nokor_mods={}";
let module = nokor_mods::Package;
fn nokor_mods_test_name() {}
let folder = "nokor-mods";
let registry = "https://github.com/nokor-rust/nokor-mods";
'''
        expected = '''use nokor_mod_package::{Content, Side};
mod nokor_mod_package { fn fixture() {} }
let link = "nokor_mod_package={}";
let module = nokor_mod_package::Package;
fn nokor_mods_test_name() {}
let folder = "nokor-mods";
let registry = "https://github.com/nokor-rust/nokor-mods";
'''
        self.assertEqual(rename.rewrite("launcher/src/native_mods/prebuilt.rs", source), expected)

    def test_generated_manifest_packages_do_not_rename_player_or_negative_strings(self):
        source = '''for name in [
    "nokor-mods",
] { let dependency = path_dep(&format!("../{name}")); }
let folder = "nokor-mods";
assert!(!dependencies.contains_key("nokor-mods"));
'''
        expected = '''for name in [
    "nokor-mod-package",
] { let dependency = path_dep(&format!("../{name}")); }
let folder = "nokor-mods";
assert!(!dependencies.contains_key("nokor-mods"));
'''
        self.assertEqual(rename.rewrite("launcher/src/native_mods/api.rs", source), expected)
        self.assertEqual(rename.rewrite("launcher/src/export.rs", source), source)

    @unittest.skipUnless(shutil.which("rustfmt"), "requires rustfmt")
    def test_verify_rejects_an_unchanged_file_that_still_needs_the_mapping(self):
        with TemporaryDirectory() as directory, patch.object(rename, "ROOT", Path(directory)):
            crate = rename.ROOT / rename.OLD_PATH
            crate.mkdir(parents=True)
            (crate / "Cargo.toml").write_text('[package]\nname = "nokor-mods"\n')
            consumer = rename.ROOT / "consumer.rs"
            consumer.write_text("use nokor_mods::Manifest;\n")
            rename.run("git", "init", "-q")
            rename.run("git", "add", "--", rename.OLD_PATH, "consumer.rs")
            rename.run("git", "-c", "user.name=Test", "-c", "user.email=test@example.invalid",
                       "commit", "-qm", "Baseline")
            rename.run("git", "mv", rename.OLD_PATH, rename.NEW_PATH)
            (rename.ROOT / rename.NEW_PATH / "Cargo.toml").write_text(
                '[package]\nname = "nokor-mod-package"\n', newline="\n")
            with self.assertRaisesRegex(AssertionError, "unexpected content change: consumer.rs"):
                rename.verify("HEAD")
            consumer.write_text("use nokor_mod_package::Manifest;\n", newline="\n")
            with redirect_stdout(io.StringIO()):
                rename.verify("HEAD")

    def test_book_filters_and_translations_obey_the_boundary(self):
        source = '{{#include ../../crates/nokor-mods/src/lib.rs}}\n(crates/nokor-mods)\ncrates/nokor-mods/**\n'
        expected = '{{#include ../../crates/nokor-mod-package/src/lib.rs}}\n(crates/nokor-mod-package)\ncrates/nokor-mod-package/**\n'
        self.assertEqual(rename.rewrite("docs/modding/src/reference.md", source), expected)
        translation = '{"native.mods": "In nokor-mods; internal type nokor_mods::Package"}'
        self.assertEqual(rename.rewrite("crates/nokor-client/assets/nokor/lang/en_us.json", translation), translation)
        self.assertEqual(rename.rewrite("roadmap/roadmap.toml", 'dev = "nokor-mods/native/"'),
                         'dev = "nokor-mods/native/"')


if __name__ == "__main__":
    unittest.main()
