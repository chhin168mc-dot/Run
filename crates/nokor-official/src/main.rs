//! The official game executable (docs/layers.md, "How a Nokor crate plugs in").
#![forbid(unsafe_code)]

/// The game identity marker for launcher imports, retained by `main`.
static GAME_IDENTITY: [u8; nokor_game::GAME_IDENTITY.len()] = nokor_game::GAME_IDENTITY;

fn main() {
    nokor_game::prepare_main_stack();
    std::hint::black_box(&GAME_IDENTITY);
    nokor_official::register();
    nokor_game::main();
}
