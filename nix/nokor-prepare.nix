# nokor-prepare: builds the game files Nokor reads from the player's own Minecraft 26.3 and the
# server jar they downloaded themselves. Nothing of Mojang's is fetched or packaged here.
#
# It works in a "root": research-lock.json (the pinned jars' hashes), the exporters' Java sources it
# compiles against those jars, and a writable .local/ for its scratch files. The store is read-only, so
# the package keeps that root in share/nokor/prepare and bin/nokor-prepare (nokor-prepare.sh)
# copies it somewhere writable unless --root is given. The exporters need a JDK of the pinned Java
# version (25): the default JAVA_HOME.
{
  lib,
  stdenv,
  rustPlatform,
  callPackage,
  coreutils,
  jdk25_headless,
  version,
}:
rustPlatform.buildRustPackage {
  pname = "nokor-prepare";
  inherit version;
  src = callPackage ./source.nix { };
  cargoLock.lockFile = ../Cargo.lock;

  cargoBuildFlags = [
    "--package=nokor-prepare"
    "--bin=nokor-prepare"
  ];

  doCheck = false;

  postInstall = ''
    root=$out/share/nokor/prepare
    install -Dm444 research-lock.json -t $root
    install -Dm444 crates/nokor-prepare/src/exporters.rs -t $root/crates/nokor-prepare/src
    mkdir -p $root/mods/nokor/src/test
    cp -r mods/nokor/src/test/java $root/mods/nokor/src/test/

    mkdir -p $out/libexec
    mv $out/bin/nokor-prepare $out/libexec/nokor-prepare
    substitute ${./nokor-prepare.sh} $out/bin/nokor-prepare \
      --subst-var out \
      --subst-var-by shell ${stdenv.shell} \
      --subst-var-by coreutils ${coreutils} \
      --subst-var-by java ${jdk25_headless}
    chmod +x $out/bin/nokor-prepare
  '';

  passthru.java = jdk25_headless;

  meta = {
    description = "Prepare Nokor's game files from your own copy of Minecraft: Java Edition 26.3";
    homepage = "https://playnokor.dev";
    license = lib.licenses.mit;
    mainProgram = "nokor-prepare";
    platforms = lib.platforms.linux ++ lib.platforms.darwin;
  };
}
