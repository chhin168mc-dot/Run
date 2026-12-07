## Nightly from arismoko/nokor

This is the modding fork at [arismoko/nokor](https://github.com/arismoko/nokor), not an official upstream Nokor release. Use the [fork launcher for Linux x86_64, Windows x64 or macOS arm64 (Apple Silicon only)](https://github.com/arismoko/nokor/releases?q=launcher%40&expanded=true) to install these signed game builds. The official Nokor launcher does not install them.

The fork launcher has separate settings, game data, accounts and updates. Microsoft sign-in is configured using upstream's application with permission; signed Nightly Play requires an account that owns Minecraft. Windows launcher packages are not Authenticode-signed: expect SmartScreen or unknown-publisher warnings. macOS launcher packages are ad hoc signed, not notarized: on macOS 14 and earlier, right-click the app and choose Open, then confirm Open; on macOS 15 and later, open it once, then use System Settings › Privacy & Security › Open Anyway and confirm.

The game archives below are not launcher installers. They include CI-tested game builds, a dedicated Linux server and the exact source pin for native mods. Compiled SDKs are separate `prebuilt-<full source SHA>` releases and must match the installed game's source revision; the source archive is not a compiled SDK.

For client development without sign-in, [build an unsigned developer base from source](https://github.com/arismoko/nokor/blob/main/docs/modding/src/how-to/native-mods/07-local-developer-builds.md) and opt into single-player-only Play with `NOKOR_LAUNCHER_DEVELOPER_OFFLINE=1`. This does not enable signed Nightly Play or account features.

Report bugs to this fork with the exact Nightly date and commit. You need your own copy of Minecraft: Java Edition.
