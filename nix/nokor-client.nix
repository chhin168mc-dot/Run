# The game (nokor-client, with sound, controllers and Nokor's extras) and nokor-ctl, the tool
# that drives it (docs/agent-control.md). Start it with `nokor-client --resources DIR`, DIR being
# what nokor-prepare wrote.
{
  lib,
  stdenv,
  rustPlatform,
  pkg-config,
  callPackage,
  alsa-lib,
  udev,
  vulkan-loader,
  wayland,
  libxkbcommon,
  libx11,
  libxcursor,
  libxi,
  libxrandr,
  libxcb,
  version,
}:
let
  # wgpu and winit open these with dlopen, so the linker never records them.
  dlopened = [
    vulkan-loader
    wayland
    libxkbcommon
    libx11
    libxcursor
    libxi
    libxrandr
    libxcb
  ];
in
rustPlatform.buildRustPackage {
  pname = "nokor-client";
  inherit version;
  src = callPackage ./source.nix { };
  cargoLock.lockFile = ../Cargo.lock;

  cargoBuildFlags = [
    "--package=nokor-client"
    "--bin=nokor-client"
    "--package=nokor-client-lib"
    "--bin=nokor-ctl"
  ];

  nativeBuildInputs = [ pkg-config ];
  buildInputs = lib.optionals stdenv.hostPlatform.isLinux [
    alsa-lib
    udev
  ];

  doCheck = false;

  postFixup = lib.optionalString stdenv.hostPlatform.isLinux ''
    patchelf --add-rpath ${lib.makeLibraryPath dlopened} $out/bin/nokor-client
  '';

  meta = {
    description = "Nokor, Minecraft: Java Edition 26.3 rewritten in Rust, and nokor-ctl";
    homepage = "https://playnokor.dev";
    license = lib.licenses.mit;
    mainProgram = "nokor-client";
    platforms = lib.platforms.linux ++ lib.platforms.darwin;
  };
}
