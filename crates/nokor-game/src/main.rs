//! Nokor: native Rust client for Minecraft Java Edition 26.3 gameplay.
#![forbid(unsafe_code)]

/// Identifies this executable as the game for launcher imports. `main` reads it so the
/// linker keeps it; it carries neither an API version nor a per-build id.
static GAME_IDENTITY: [u8; nokor_mod_package::game_identity::MARK.len()] =
    nokor_mod_package::game_identity::MARK;

fn main() {
    nokor_guest_stack::prepare_main();
    std::hint::black_box(&GAME_IDENTITY);
    nokor_game::main();
}
