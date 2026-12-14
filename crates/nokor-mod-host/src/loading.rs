//! Installed native + external WebAssembly mod code loading above the engine (`docs/layers.md`).
//!
//! Scans `<game_dir>/mods/` and `<game_dir>/nokor-mods/` via `external_mods` + `nokor_mod_wasm`,
//! resolves dependency order alongside compiled-in native mods, and installs all `ModEntry` hooks
//! before the engine seals.

use mod_api::__private::game::Fields;

/// Load installed native code, register its dependency-ordered entries,
/// and start the engine. Keep the validated startup lease alive for the whole run.
pub fn main_with(
    mods: Vec<mod_api::ModEntry>,
    slots: &[crate::SlotListener],
    built: &'static [mod_api::__private::native::BuiltMod],
    startup: nokor_client::entry::Startup,
) {
    nokor_engine_slots::install_seal(mod_points::__private::seal)
        .expect("engine seal provider must be installed once before startup");
    // Platform instrumentation must precede registration and the first mod guard.
    if let Err(error) = mod_api::__private::initialize() {
        eprintln!("Nokor: refusing startup because mod instrumentation is unavailable: {error}");
        std::process::exit(1);
    }
    if let Err(error) = nokor_engine_slots::install_platform(nokor_engine_slots::Platform {
        install_packages: mod_api::__private::install_packages,
        install_registration_data: mod_api::__private::install_registration_data,
        install_parts: mod_api::__private::install_parts,
        profiler_is_enabled: mod_api::__private::profiler::is_enabled,
        profiler_start: mod_api::__private::profiler::start,
        profiler_stop: mod_api::__private::profiler::stop,
        profiler_summary: mod_api::__private::profiler::summary,
        profiler_firefox_profile: mod_api::__private::profiler::firefox_profile,
    }) {
        eprintln!("Nokor: {error}");
        std::process::exit(1);
    }
    let exe = std::env::current_exe();
    let native: Result<_, Box<dyn std::error::Error + Send + Sync>> = exe
        .as_ref()
        .map_err(|e| e.to_string().into())
        .and_then(|exe| {
            nokor_mod_package::runtime::Runtime::load(exe, built).map_err(Into::into)
        });
    let native = match native {
        Ok(native) => native,
        Err(error) => {
            eprintln!("Nokor: {error}");
            std::process::exit(1);
        }
    };
    mod_render::render::install();
    nokor_client::entry::start(
        native,
        |native, launch| load_code(mods, slots, native, launch),
        code_runtime(),
        startup,
    );
}

/// The installed native + external WebAssembly code in one dependency order, installed for
/// dispatch: `mods` (built-in native entries or Android native libraries), `slots` (their typed
/// listeners), plus external `.wasm` / `.hmod` mods scanned from `mods/` and `nokor-mods/`.
pub fn load_code(
    mods: Vec<mod_api::ModEntry>,
    slots: &[crate::SlotListener],
    native: &nokor_mod_package::runtime::Runtime,
    launch: &nokor_mod_package::selection::LaunchArguments,
) -> (Vec<&'static str>, ()) {
    let code_manifests: Vec<_> = native
        .packages()
        .iter()
        .map(|p| &p.manifest)
        .filter(|m| mods.iter().any(|entry| entry.fields().id == m.id))
        .collect();
    assert_eq!(
        code_manifests.len(),
        mods.len(),
        "loaded code has checked manifests"
    );

    let side = launch.installation_side();
    let declared: Vec<_> = code_manifests
        .iter()
        .map(|m| nokor_mod_package::dependencies::from_manifest(&m.dependencies, side))
        .collect();
    let inputs: Vec<_> = code_manifests
        .iter()
        .zip(&declared)
        .map(|(m, dependencies)| nokor_mod_package::dependencies::Mod {
            id: &m.id,
            version: &m.version,
            has_api: true,
            code: true,
            dependencies,
        })
        .collect();

    // Scan `<game_dir>/mods/` and `<game_dir>/nokor-mods/` for external WebAssembly mods.
    let wasm_loaded = crate::external_mods::load_external_mods(launch);

    let mut all_entries = mods;
    let mut active_wasm_manifests = Vec::new();
    let mut seen_code_ids: std::collections::HashSet<String> = all_entries
        .iter()
        .map(|entry| entry.fields().id.to_owned())
        .collect();
    for (entry, manifest) in wasm_loaded.mods.into_iter().zip(wasm_loaded.manifests) {
        if seen_code_ids.insert(manifest.id.clone()) {
            all_entries.push(entry);
            active_wasm_manifests.push(manifest);
        } else {
            log::warn!(
                "Horizon external mod `{}` skipped because a native mod with that id is already active",
                manifest.id
            );
        }
    }

    let code_ids: std::collections::HashSet<&'static str> =
        all_entries.iter().map(|entry| entry.fields().id).collect();
    let settings = nokor_mod_package::mod_list::ModList::load(&launch.context.game_dir);
    let content: Vec<_> = nokor_mod_package::selection::content_packages(
        &launch.context.game_dir,
        &settings.enabled,
        &launch.context.dev_mods,
    )
    .collect();

    let manifests: Vec<_> = code_manifests
        .iter()
        .copied()
        .chain(active_wasm_manifests.iter())
        .chain(
            content
                .iter()
                .filter(|source| {
                    let manifest = &source.package.manifest;
                    !code_ids.contains(manifest.id.as_str())
                        && !wasm_refused(&manifest.id)
                })
                .map(|source| &source.package.manifest),
        )
        .collect();

    let order = nokor_mod_package::dependencies::Overrides::read(
        &launch
            .context
            .game_dir
            .join(nokor_mod_package::mod_list::DIR),
    )
    .and_then(|overrides| {
        let resolution =
            nokor_mod_package::dependencies::resolve_manifests(&manifests, side, &overrides)
                .map_err(|error| error.to_string())?;
        nokor_mod_package::dependencies::resolve_links(&inputs)
            .map_err(|error| format!("code link requirements refused: {error}"))?;
        Ok(resolution)
    })
    .unwrap_or_else(|error| {
        eprintln!("Nokor: mod load refused: {error}");
        nokor_client::logging::flush();
        std::process::exit(1);
    });

    for warning in &order.warnings {
        log::warn!("Nokor: {warning}");
    }

    // What every level.dat this game saves records (`fml.LoadingModList`).
    nokor_client::save::level_mods::set_loaded(Some(
        order
            .order
            .iter()
            .filter(|&&i| code_ids.contains(manifests[i].id.as_str()))
            .map(|&i| nokor_client::save::level_mods::ModRecord {
                id: manifests[i].id.clone(),
                version: manifests[i].version.clone(),
            })
            .collect(),
    ));

    let mut entries: std::collections::BTreeMap<_, _> = all_entries
        .into_iter()
        .map(|entry| (entry.fields().id, entry))
        .collect();
    let ordered_mods: Vec<_> = order
        .order
        .into_iter()
        .filter(|&i| code_ids.contains(manifests[i].id.as_str()))
        .map(|i| entries.remove(manifests[i].id.as_str()).unwrap())
        .collect();
    let ids: Vec<_> = ordered_mods.iter().map(|entry| entry.fields().id).collect();
    mod_api::__private::install(ordered_mods.into());

    for &id in &ids {
        for slot in slots.iter().filter(|slot| slot.id() == id) {
            if let Err(error) = mod_points::register(slot) {
                log::error!("Nokor: {id}: {error}");
                nokor_client::logging::flush();
                std::process::exit(1);
            }
        }
    }

    (ids, ())
}

/// The WebAssembly + native code runtime services for `entry::start`.
pub fn code_runtime() -> nokor_client::entry::CodeRuntime {
    nokor_client::entry::CodeRuntime {
        initialize: |inventory| nokor_mod_wasm::initialize(inventory),
        refusal: |id| nokor_mod_wasm::refusal(id).map(|why| why.to_string()),
        startup_refused: wasm_refused,
    }
}

fn wasm_refused(id: &str) -> bool {
    nokor_mod_wasm::refusal(id).is_some()
}
