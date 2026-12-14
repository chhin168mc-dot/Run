//! Cross-platform `mods/` external mod scanner and WebAssembly runtime loader.
//!
//! Scans `<game_dir>/mods/` (alongside `<game_dir>/nokor-mods/`) at startup and loads
//! sandboxed `mod.wasm` packages using `wasmtime` (Cranelift JIT on PC, Pulley bytecode
//! interpreter on Android). External mods register custom blocks, items, events, and commands
//! through `mod_api::Hooks` without recompiling Horizon/Nokor.

use nokor_mod_package::{
    find_external,
    mod_list::{DIR, EXTERNAL_DIR},
    selection::{Argument, LaunchArguments},
};
use std::path::PathBuf;

/// Resolve the active `--player-dir` when provided, or fall back to the shared game home.
pub fn resolve_player_dir(launch: &LaunchArguments) -> PathBuf {
    launch
        .rest
        .iter()
        .find_map(|arg| match arg {
            Argument::Value(name, value) if name == "--player-dir" => {
                Some(std::path::absolute(value).unwrap_or_else(|_| PathBuf::from(value)))
            }
            _ => None,
        })
        .unwrap_or_else(|| launch.context.home.clone())
}

/// Ensure `<game_dir>/mods/` exists and load all external WebAssembly mods on startup.
pub fn load_external_mods(launch: &LaunchArguments) -> nokor_mod_wasm::Loaded {
    let game_dir = &launch.context.game_dir;
    let mods_dir = game_dir.join(EXTERNAL_DIR);
    if !mods_dir.exists() {
        let _ = std::fs::create_dir_all(&mods_dir);
    }

    let discovered_external = find_external(&mods_dir);
    let discovered_nokor = nokor_mod_package::find(&game_dir.join(DIR));
    log::info!(
        "Horizon external mod scanner: found {} package(s) in {} and {} in {}",
        discovered_external.len(),
        mods_dir.display(),
        discovered_nokor.len(),
        game_dir.join(DIR).display(),
    );

    let player_dir = resolve_player_dir(launch);
    let loaded = nokor_mod_wasm::load_installed(launch, &player_dir);
    if !loaded.mods.is_empty() {
        let ids: Vec<_> = loaded.manifests.iter().map(|m| m.id.as_str()).collect();
        log::info!(
            "Horizon external mod loader: mounted {} WebAssembly mod(s): {:?}",
            loaded.mods.len(),
            ids
        );
    }
    for (id, reason) in &loaded.refused {
        log::warn!("Horizon external mod `{id}` refused at startup: {reason}");
    }
    loaded
}
