# nokor-server in a container (docs/server.md, section 3). Build context: the repository root:
#   docker build -f packaging/server/Dockerfile -t nokor-server .
#
# The image holds none of Minecraft's files. Prepare them on the host from your own Minecraft 26.3
# (nokor-prepare --prepare, see packaging/PLAY.txt) and mount the folder it writes, read-only:
#   docker run -d --name nokor -p 25565:25565 --stop-timeout 180 \
#     -v nokor-data:/data \
#     -v /path/to/.local/nokor-client/26.3:/opt/nokor/.local/nokor-client/26.3:ro \
#     -e NOKOR_EULA=true -e NOKOR_WHITELIST=true -e NOKOR_PLAYERS=Alex,Steve -e NOKOR_OP=Alex \
#     nokor-server
#
# NOKOR_EULA=true accepts the Minecraft EULA (https://aka.ms/MinecraftEULA) for this server. The first
# start writes /data/server.toml from NOKOR_* (EULA, WORLD, SEED, PORT, WHITELIST, PLAYERS, OP); later
# starts use the file. Manage it with `docker exec nokor nokor-server status|cmd|backup|logs ...`.
FROM rust:1-slim-bookworm AS build
WORKDIR /src
COPY . .
# The server build of the game (no sound, no controllers: it needs neither ALSA nor udev) as nokor-engine.
RUN cargo build --release --locked -p nokor-game --no-default-features --bin nokor-client \
    && cargo build --release --locked -p nokor-server --bin nokor-server \
    && mkdir /out && cp target/release/nokor-client /out/nokor-engine && cp target/release/nokor-server /out/

FROM debian:bookworm-slim
RUN useradd --system --home-dir /data --shell /usr/sbin/nologin nokor \
    && mkdir -p /data /opt/nokor/.local/nokor-client \
    && chown nokor:nokor /data
COPY --from=build /out/ /opt/nokor/
ENV PATH=/opt/nokor:$PATH \
    NOKOR_NO_AUDIO=1
WORKDIR /data
VOLUME /data
EXPOSE 25565
USER nokor
# SIGTERM makes nokor-server stop the game cleanly (it saves first): give it --stop-timeout 180.
CMD ["sh", "-c", "test -f server.toml || nokor-server init --yes || exit 1; exec nokor-server run"]
