# The Play with friends relay, for anyone to run (docs/play-with-friends.md, "Running your own relay").
# Build context: the repository root (the workspace's manifests and lockfile):
#   docker build -f crates/nokor-relay/Dockerfile -t nokor-relay .
FROM rust:1-slim-bookworm AS build
WORKDIR /src
COPY . .
RUN cargo build --release --locked -p nokor-relay \
    && cp target/release/nokor-relay /nokor-relay

FROM debian:bookworm-slim
COPY --from=build /nokor-relay /usr/local/bin/nokor-relay
ENV PORT=7000
EXPOSE 7000
USER nobody
CMD ["nokor-relay"]
