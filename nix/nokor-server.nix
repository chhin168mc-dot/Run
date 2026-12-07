# nokor-server: server.toml, the CLI and the supervisor. It finds the game beside itself, so the
# engine is linked into the same bin/ (crates/nokor-server/src/engine.rs `program_in`).
{
  lib,
  rustPlatform,
  pkg-config,
  callPackage,
  nokor-engine,
  version,
}:
rustPlatform.buildRustPackage {
  pname = "nokor-server";
  inherit version;
  src = callPackage ./source.nix { };
  cargoLock.lockFile = ../Cargo.lock;

  cargoBuildFlags = [
    "--package=nokor-server"
    "--bin=nokor-server"
  ];

  nativeBuildInputs = [ pkg-config ];

  doCheck = false;

  postInstall = ''
    ln -s ${lib.getExe nokor-engine} $out/bin/nokor-engine
  '';

  passthru.engine = nokor-engine;

  meta = {
    description = "Host a Minecraft: Java Edition 26.3 server with Nokor, the game rewritten in Rust";
    longDescription = ''
      Holds none of Mojang's files: the server reads the game files you prepare from your own copy of
      Minecraft 26.3 with nokor-prepare (docs/hosting.md).
    '';
    homepage = "https://playnokor.dev";
    license = lib.licenses.mit;
    mainProgram = "nokor-server";
    platforms = lib.platforms.linux ++ lib.platforms.darwin;
  };
}
