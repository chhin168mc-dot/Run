/// The release assets of each system Nokor ships for: (OS, architecture, the game, the launcher).
/// game-build.yml builds the game's, nightly-build.yml signs and publishes them, and launcher.yml
/// builds the launcher's (`platform_assets_are_published`).
pub const PLATFORMS: [(&str, &str, &str, &str); 5] = [
    (
        "linux",
        "x86_64",
        "nokor-linux-x86_64.tar.gz",
        if cfg!(nokor_fork_launcher) {
            "nokor-fork-launcher-linux-x86_64.tar.gz"
        } else {
            "nokor-launcher-linux-x86_64.tar.gz"
        },
    ),
    (
        "macos",
        "aarch64",
        "nokor-macos-arm64.zip",
        if cfg!(nokor_fork_launcher) {
            "nokor-fork-launcher-macos-arm64.zip"
        } else {
            "nokor-launcher-macos-arm64.zip"
        },
    ),
    // Intel Macs (#1161).
    (
        "macos",
        "x86_64",
        "nokor-macos-x64.zip",
        if cfg!(nokor_fork_launcher) {
            "nokor-fork-launcher-macos-x64.zip"
        } else {
            "nokor-launcher-macos-x64.zip"
        },
    ),
    (
        "windows",
        "x86_64",
        "nokor-windows-x64.zip",
        if cfg!(nokor_fork_launcher) {
            "nokor-fork-launcher-windows-x64.zip"
        } else {
            "nokor-launcher-windows-x64.zip"
        },
    ),
    (
        "windows",
        "aarch64",
        "nokor-windows-arm64.zip",
        if cfg!(nokor_fork_launcher) {
            "nokor-fork-launcher-windows-arm64.zip"
        } else {
            "nokor-launcher-windows-arm64.zip"
        },
    ),
];
