# Horizon / Nokor External `mods/` Dynamic Mod Loader & Modding API

## 1. Cross-Platform Architecture (PC & Android)
Horizon (`nokor-mod-host` + `nokor-mod-wasm`) uses **WebAssembly via `wasmtime` 50**:
- **PC (Windows / Linux / macOS)**: Compiles `mod.wasm` via **Cranelift** JIT with `.nokor-cache/wasm/` caching and isolated Unix compiler subprocesses.
- **Android (ARM64 / ARM32)**: Runs the exact same `mod.wasm` via **Pulley** bytecode interpreter (`pulley64` / `pulley32`) automatically when JIT / `execmem` is restricted by Android W^X/SELinux (or when `NOKOR_WASM_PULLEY=1` is set).
- **Sandboxed**: Epoch-interrupted execution budgets, bounded linear memory (`wasm.memory_cap_mib`), and zero unsafe ABI mismatch crashes (unlike raw `.dll`/`.so` `libloading`).

## 2. Exact `Cargo.toml` Dependencies
In `crates/nokor-mod-host/Cargo.toml`:
```toml
[dependencies]
nokor-mod-package = { path = "../nokor-mod-package", default-features = false, features = ["index"] }
nokor-mod-wasm = { path = "../nokor-mod-wasm" }
mod-api = { package = "nokor-mod-api", path = "../nokor-mod-api" }
```
In `crates/nokor-mod-wasm/Cargo.toml`:
```toml
[dependencies]
wasmtime = { version = "50", default-features = false, features = ["anyhow", "cranelift", "runtime", "std", "parallel-compilation", "pulley", "threads"] }
wasmparser = "0.261"
```

## 3. Where Code Was Inserted
1. `crates/nokor-mod-package/src/mod_list.rs`: Added `EXTERNAL_DIR = "mods"`.
2. `crates/nokor-mod-package/src/manifest.rs`: Added `find_external(dir)` scanning `.hmod`, `.zip`, and unpacked mod folders with `nokor-mod.toml`.
3. `crates/nokor-mod-package/src/selection.rs`: Extended `content_packages` to scan `<game_dir>/mods/` (auto-enabled unless `mod.<id>:false` in `nokor-mods.txt`) alongside `nokor-mods/`.
4. `crates/nokor-mod-wasm/src/runtime.rs`: Added `configure_pulley` + Android Pulley fallback in `engine()` / `engine_config()`.
5. `crates/nokor-mod-wasm/src/lib.rs`: Updated `load_installed` to scan `<game_dir>/mods/` and check `nokor-wasm-std.wasm` beside the game directory too.
6. `crates/nokor-mod-host/src/external_mods.rs` *(new)*: Startup `mods/` directory scanner & external WASM loader.
7. `crates/nokor-mod-host/src/lib.rs`: Exported `external_mods` and restored `nokor_mod_wasm::compile_child` in `exit_if_compile_child()`.
8. `crates/nokor-mod-host/src/loading.rs`: Re-enabled WebAssembly mods in `load_code` and `code_runtime()`, merging native + external WASM `ModEntry` hooks in dependency order.
9. `crates/nokor-client/src/game/modding/mods/mod.rs` & `world_content.rs`: Surfaced `mods/` packages in the Mods screen and world block/item registry tracking.

## 4. Building & Installing the Example Mod (`docs/modding/examples/copper-external-mod/`)
```bash
cd docs/modding/examples/copper-external-mod
cargo nokor-mod build --wasm
# Copy target/nokor-mod/copper_external_mod.hmod into <game_dir>/mods/
```
The example mod demonstrates:
- Custom Block (`copper_external_mod:copper_lamp`) & Item (`copper_external_mod:copper_wand`) with custom PNG textures (`assets/copper_external_mod/textures/...`)
- Interactive `BlockPart` and `ItemPart`
- `player_logged_in`, `break_block`, `living_damage_pre`, and `server_tick` event hooks
- Custom chat commands (`/copper status`, `/copper shield <enabled>`) via `register_commands` + `run_mod_command`
