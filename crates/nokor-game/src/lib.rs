//! The game as the platform runs it, for an executable to start (docs/layers.md, "How a Nokor
//! crate plugs in"). The official executable (`nokor-official`, Nokor layer) registers its
//! hooks (`nokor_platform::hooks`) and then calls [`main`]; it never names an engine crate.
//!
//! An executable built on it:
//!
//! ```ignore
//! static GAME_IDENTITY: [u8; nokor_game::GAME_IDENTITY.len()] = nokor_game::GAME_IDENTITY;
//!
//! fn main() {
//!     nokor_game::prepare_main_stack();
//!     std::hint::black_box(&GAME_IDENTITY);
//!     my_crate::register();
//!     nokor_game::main();
//! }
//! ```
//!
//! The platform's own parts register here, in [`main`], as they leave the engine (layer plan M6).
#![forbid(unsafe_code)]

/// Identifies an executable as the game for launcher imports, without an API version or build id.
pub const GAME_IDENTITY: [u8; nokor_mod_package::game_identity::MARK.len()] =
    nokor_mod_package::game_identity::MARK;

/// Runs the game with the hooks registered so far, and returns when it ends. Register hooks
/// (`nokor_platform::hooks::register`) before calling it.
pub fn main() {
    nokor_guest_stack::prepare_main();
    nokor_mod_host::exit_if_compile_child();
    let startup = nokor_client::entry::prepare();
    std::hint::black_box(&nokor_mod_package::holder::CAPABILITY);
    nokor_mod_host::main_with(Vec::new(), &[], &[], startup);
}

/// Establish the executable main thread stack before initialization.
pub use nokor_guest_stack::prepare_main as prepare_main_stack;
