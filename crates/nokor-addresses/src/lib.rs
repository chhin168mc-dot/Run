//! Every built-in address of an outside service vanilla doesn't contact, in one place
//! (docs/layers.md#built-in-addresses). `tools/check_addresses.py` keeps new ones from going
//! anywhere else.
//!
//! This is a Nokor-layer crate: the engine and the platform never depend on it. Platform code
//! that talks to a service gets the address passed in from a Nokor crate.

/// Nokor's official survival server (SMP), offered once at the top of the server list by the
/// game and the launcher (`launcher/links.json` may name another). Its SRV record leads to the
/// port.
pub const OFFICIAL_SERVER: &str = "play.playnokor.dev";

/// The official server's earlier addresses: the game and the launcher move a server list's
/// entries for them to [`OFFICIAL_SERVER`], once. A move appends the old address here (and to
/// `official_server_previous` in `launcher/links.json`).
pub const OFFICIAL_SERVER_PREVIOUS: &[&str] = &["nokor.bunchy7s.dev"];

/// Afri-Network, a partner server the game added once below the official server (#9299) until
/// the partnership ended: kept so the game can take back out the entry it added.
pub const WITHDRAWN_PARTNER_SERVER: &str = "afri-network.co.za";

/// [`OFFICIAL_SERVER`] with the port its SRV record gives, for askers that don't look SRV up
/// (the telemetry server's status checks).
pub const OFFICIAL_SERVER_STATUS: &str = "play.playnokor.dev:24454";

/// Nokor's website, where the launcher is downloaded: the game started without its prepared
/// files sends the player there.
pub const WEBSITE: &str = "https://playnokor.dev";

/// The cosmetics service: cosmetics, emotes, "Show me as a Nokor player"
/// (`NOKOR_COSMETICS_API` overrides it).
pub const COSMETICS_API: &str = "https://cosmetics.playnokor.dev";

/// The telemetry ingest server (`crates/nokor-telemetry-server`): opt-in telemetry, the
/// "I'm playing" ping, benchmark uploads (`NOKOR_TELEMETRY_URL` overrides it).
pub const TELEMETRY: &str = "https://telemetry.playnokor.dev";

/// The performance viewer page a saved capture opens in (`NOKOR_PERF_VIEWER` overrides it).
pub const PERF_VIEWER: &str = "https://playnokor.dev/perf";

/// The capture upload API behind Share (`NOKOR_PERF_CAPTURES` overrides it).
pub const PERF_CAPTURES: &str = "https://playnokor.dev/api/perf/captures";

/// Public STUN servers for Play with Friends' NAT discovery: two independent operators, so one
/// outage doesn't break discovery (`NOKOR_STUN_SERVERS` overrides them).
pub const STUN_SERVERS: &[&str] = &["stun.cloudflare.com:3478", "stun.l.google.com:19302"];

/// Play with Friends' troubleshooting page, shown to hosts nobody can reach.
pub const FRIENDS_HELP: &str =
    "https://github.com/nokor-rust/nokor/blob/main/docs/play-with-friends.md#troubleshooting";

/// Nokor community invite used by launcher defaults.
pub const COMMUNITY_DISCORD: &str = "https://discord.gg/playnokor";

/// The sponsoring hosting provider’s referral page.
pub const HOSTING_PARTNER: &str = "https://my.sculkhosting.com/ref/nokor";

/// The official cosmetics shop.
pub const SHOP: &str = "https://playnokor.dev/shop";

/// The official launcher installer's product home.
pub const LAUNCHER_ABOUT: &str = "https://playnokor.dev";

/// The separately branded arismoko fork launcher installer's product home.
pub const FORK_LAUNCHER_ABOUT: &str = "https://github.com/arismoko/nokor";

/// Cargo's canonical source identity for the crates.io registry.
pub const CARGO_CRATES_IO_SOURCE: &str = "registry+https://github.com/rust-lang/crates.io-index";

/// The pinned nokor-mixins archive the launcher downloads for `[[native.mixin]]` builds.
pub const NOKOR_MIXINS_SOURCE: &str =
    "https://codeload.github.com/nokor-rust/nokor-mixins/tar.gz";

/// Where the fork releases the prebuilt nokor-mixins tool; a release's tag and file follow.
pub const MIXINS_TOOL_RELEASES: &str = "https://github.com/arismoko/nokor/releases/download";

/// Where the fork publishes each game build's mod SDK (`sdk-<build id>`) and the game releases
/// whose `sdk.json` names their build; a release's tag and file follow. `NOKOR_SDK_BASE`
/// overrides it.
pub const SDK_RELEASES: &str = "https://github.com/arismoko/nokor/releases/download";

/// The fork's newest releases, which `cargo nokor-mod` reads to find the one SDK a short sha names.
pub const SDK_RELEASE_LIST: &str =
    "https://api.github.com/repos/arismoko/nokor/releases?per_page=100";
