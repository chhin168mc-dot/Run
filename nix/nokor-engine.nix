# The server build of the game (`nokor-client --no-default-features`): the game without sound,
# controllers or Nokor's online extras, so it links neither ALSA nor udev. nokor-server runs it
# headless as `nokor-engine` (docs/hosting.md, packaging/server/Dockerfile).
{
  lib,
  rustPlatform,
  pkg-config,
  callPackage,
  version,
}:
rustPlatform.buildRustPackage {
  pname = "nokor-engine";
  inherit version;
  src = callPackage ./source.nix { };
  cargoLock.lockFile = ../Cargo.lock;

  cargoBuildFlags = [
    "--package=nokor-client"
    "--bin=nokor-client"
  ];
  buildNoDefaultFeatures = true;

  nativeBuildInputs = [ pkg-config ];

  # The game's tests read the prepared vanilla files in .local/, which a build never has.
  doCheck = false;

  postInstall = ''
    mv $out/bin/nokor-client $out/bin/nokor-engine
  '';

  meta = {
    description = "Nokor's headless game engine, run by nokor-server";
    homepage = "https://playnokor.dev";
    license = lib.licenses.mit;
    mainProgram = "nokor-engine";
    platforms = lib.platforms.linux ++ lib.platforms.darwin;
  };
}
