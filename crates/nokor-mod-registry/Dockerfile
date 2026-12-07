# Built from the repository root: docker build -f crates/nokor-mod-registry/Dockerfile .
FROM rust:1-slim AS build
WORKDIR /src
# The root manifest only for the shared crate's workspace settings (edition, lints).
COPY Cargo.toml Cargo.toml
# Every crate the registry's Cargo.lock builds from a path (tests/test_service_images.py checks the list); cargo needs
# an optional dependency's manifest even with its feature off (nokor-shader-api).
COPY crates/nokor-core crates/nokor-core
COPY crates/nokor-mod-api-gen crates/nokor-mod-api-gen
COPY crates/nokor-game-discovery crates/nokor-game-discovery
COPY crates/nokor-mod-vocab crates/nokor-mod-vocab
# Vocab generation tracks native hook declarations without building gameplay.
COPY crates/nokor-client/src/game/native_hooks crates/nokor-client/src/game/native_hooks
COPY crates/nokor-mod-runtime crates/nokor-mod-runtime
COPY crates/nokor-mod-api-macros crates/nokor-mod-api-macros
COPY crates/nokor-mod-point-shape crates/nokor-mod-point-shape
COPY crates/nokor-mod-source crates/nokor-mod-source
COPY crates/nokor-mod-surface crates/nokor-mod-surface
COPY crates/nokor-mod-package crates/nokor-mod-package
COPY crates/nokor-release-sign crates/nokor-release-sign
COPY crates/nokor-shader-api crates/nokor-shader-api
COPY crates/nokor-mod-registry crates/nokor-mod-registry
RUN cargo build --release --locked --manifest-path crates/nokor-mod-registry/Cargo.toml

FROM debian:stable-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=build /src/crates/nokor-mod-registry/target/release/nokor-mod-registry /usr/local/bin/
ENV REGISTRY_DB=/data/registry.sqlite3
# Railway mounts the ratings' volume at /data owned by root: hand it to nobody, then run as nobody (setpriv is
# util-linux's, in every Debian image).
CMD ["sh", "-c", "mkdir -p /data && chown nobody:nogroup /data && exec setpriv --reuid=nobody --regid=nogroup --clear-groups nokor-mod-registry"]
