//! The official game: the platform's game (`nokor-game`) with Nokor's own in-game parts
//! plugged in through the platform's hooks (docs/layers.md, "How a Nokor crate plugs in").
//! The release builds ship its executable under the game's name, `nokor-client`
//! (`game-build.yml`); nokor-client keeps its own plain executable.
//!
//! Each Nokor crate that runs in the game gives a `&'static` value implementing
//! `nokor_platform::hooks::Hooks`, and its settings store and pages if it has any, and
//! [`register`] adds them. Nothing here depends on an engine crate.
#![forbid(unsafe_code)]

use nokor_platform::hooks::{self, Hooks};
use nokor_platform::{pages, settings};

/// Every Nokor part in the game, in the order its hooks run.
const PARTS: [&dyn Hooks; 5] = [
    // The anonymous "I'm playing" ping.
    &nokor_heartbeat::HOOKS,
    // Play with Friends: `friend:` addresses join through its tunnel.
    &nokor_friends::game::HOOKS,
    // The official server in the player's server list.
    &nokor_official_servers::HOOKS,
    // "Playing Nokor" on the player's Discord profile.
    &nokor_discord::HOOKS,
    // Open and Share for saved performance captures.
    &nokor_perf_share::HOOKS,
];
/// Their settings, in the player's settings files.
const STORES: [&dyn settings::Store; 1] = [&nokor_discord::SETTING];
/// Their rows and pages in the options screens.
const PAGES: [&dyn pages::Page; 1] = [&nokor_discord::SECTION];

/// Registers Nokor's in-game parts with the game. The executable calls it before it runs the
/// game, and so does the launcher's generated executable for native mods.
pub fn register() {
    let late = PARTS.into_iter().map(hooks::register);
    let late = late.chain(STORES.into_iter().map(settings::register));
    for result in late.chain(PAGES.into_iter().map(pages::register)) {
        if let Err(e) = result {
            // The executable registered after starting the game: a bug, not a player's problem.
            log::warn!("Nokor: an in-game part did not register: {e}");
        }
    }
}
