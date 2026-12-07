# Nix and NixOS

The repository is a flake (`flake.nix`, and the game's packages in `nix/`). It builds Nokor from source with nixpkgs'
`rustPlatform` and holds none of Mojang's files: the game files still come from `nokor-prepare` and your own
copy of Minecraft 26.3, as everywhere else ([hosting.md](hosting.md), step 2).

| Package | What | Systems |
|---|---|---|
| `nokor-server` | `nokor-server`, with `nokor-engine` (the game without sound or controllers) beside it | Linux, macOS (Apple Silicon) |
| `nokor-engine` | The server build of the game alone | Linux, macOS |
| `nokor-prepare` | `nokor-prepare`, with a JDK 25 for the exporters it compiles | Linux, macOS |
| `nokor-client` | The game and `nokor-ctl` | Linux, macOS |
| `nokor-launcher` | The launcher in an FHS environment (it builds native mods with Cargo) | Linux |

```sh
nix run github:nokor-rust/nokor#nokor-server -- --version
nix profile install github:nokor-rust/nokor#nokor-server
```

`overlays.default` adds them to `pkgs`; on Linux, `nix develop` gives the build environment of the workspace.

## Preparing the game files

`nokor-prepare` works in a writable folder (its pinned hashes, the exporters' sources, scratch files). The
Nix wrapper copies one to `$NOKOR_PREPARE_ROOT`, by default `~/.local/share/nokor-nix/prepare`, unless you
pass `--root`. Write the files where you want them with `--output`:

```sh
nokor-prepare --prepare --server-jar ~/Downloads/server.jar --output ~/nokor/26.3
```

## A server on NixOS: `services.nokor-server`

```nix
{
  inputs.nokor.url = "github:nokor-rust/nokor";

  outputs = { nixpkgs, nokor, ... }: {
    nixosConfigurations.box = nixpkgs.lib.nixosSystem {
      system = "x86_64-linux";
      modules = [
        nokor.nixosModules.nokor-server
        {
          services.nokor-server = {
            enable = true;
            eula = true;                      # you agree to https://aka.ms/MinecraftEULA
            openFirewall = true;              # port 25565 by default
            resources = "/srv/nokor/26.3";  # the folder nokor-prepare wrote, copied here
            init = { world = "survival"; players = [ "Alex" ]; op = "Alex"; };
            settings = { "world.difficulty" = "hard"; "server.max_players" = 10; };
          };
        }
      ];
    };
  };
}
```

- The server folder is `/var/lib/nokor-server` (`dataDir`), owned by the `nokor-server` user. The first
  start writes `server.toml` from `init`, as `nokor-server init` would. Every start then sets `port`,
  `resources` and `settings` with `nokor-server config set`, which checks them and keeps the rest of the
  file: the settings you don't name stay yours to edit.
- Give paths as strings, not Nix paths: a Nix path would copy the game files into the world-readable store.
- The service runs `nokor-server run` and stops it with SIGTERM, which saves the world first. Manage it as
  that user: `sudo -u nokor-server nokor-server --dir /var/lib/nokor-server status` (or `cmd`, `logs`,
  `backup`...).
- Nix decides the release: the update check is off (`NOKOR_NO_UPDATE_CHECK=1`) and `nokor-server update`
  refuses, since this isn't an install.sh install.
- The unit is hardened (read-only system, no home folders, no capabilities, its own `/tmp` and devices). A
  `resources` folder under `/home` isn't visible to it: keep it elsewhere, such as `/srv`.

### Preparing on the server

Instead of `resources`, `prepare` runs `nokor-prepare` before the server starts, from files you put on the
machine yourself: the 26.3 `server.jar` and a copy of the official launcher's game folder with 26.3 played
once (`versions/26.3`, `libraries`, `assets`), readable by the `nokor-server` user.

```nix
services.nokor-server.prepare = {
  enable = true;
  serverJar = "/srv/nokor/server.jar";
  minecraftDir = "/srv/nokor/minecraft";
};
```

It writes `/var/lib/nokor-server/game-files`, and runs again only when the `nokor-prepare` package or
those paths change. The `nokor-server-prepare` unit has no network at all: nothing is ever downloaded.
