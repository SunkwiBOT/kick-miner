# syntax=docker/dockerfile:1.7

FROM --platform=$BUILDPLATFORM docker.io/tonistiigi/xx:1.10.0@sha256:40fe21f44bb8cddf1eb1226db190d0a984118f62ee02a91b77d99448d28264a6 AS xx

FROM --platform=$BUILDPLATFORM docker.io/library/node:26-alpine@sha256:5f34ae846dc28d3666d2929d94301a3cf79ca946c36f467525ee869dfb171e33 AS dashboard

WORKDIR /build

COPY package.json package-lock.json .npmrc ./

RUN npm ci --no-audit --no-fund

COPY vite.config.js ./
COPY project.inlang ./project.inlang
COPY messages ./messages
COPY ui ./ui
# ! « Add an account » reads Miner Connect's session format, address and logo.
COPY miner-connect ./miner-connect

RUN npm run build

# ! Rust 1.100.1, the version rust-toolchain.toml pins: change both together.
FROM --platform=$BUILDPLATFORM docker.io/library/rust:1.100-alpine@sha256:68c96a48cf7f805dc474b7f73379b03b79753d9894bf35d2fbdfa5c59b06e8b0 AS build

COPY --from=xx / /

RUN apk add --no-cache \
    clang \
    lld \
    cmake \
    make \
    perl

WORKDIR /build

COPY Cargo.toml Cargo.lock ./
COPY messages ./messages
COPY miner-core ./miner-core
COPY --from=dashboard /build/node_modules/miner-kit ./node_modules/miner-kit
COPY miner-server ./miner-server
COPY src-tauri/Cargo.toml ./src-tauri/Cargo.toml

# ! The desktop crate is a workspace member: an empty stand-in is enough here.
RUN mkdir -p src-tauri/src \
    && echo 'fn main() {}' > src-tauri/src/main.rs \
    && echo 'fn main() {}' > src-tauri/build.rs

RUN --mount=type=cache,target=/usr/local/cargo/registry \
    cargo fetch --locked

COPY --from=dashboard /build/ui/dist ./ui/dist

ARG TARGETPLATFORM

RUN xx-apk add --no-cache \
    musl-dev \
    gcc

# ! The target cache outlives this build and cargo trusts file times: a source older than the
# artifacts there (an archive or checkout of an older commit) would ship another commit's binary.
# Every source is made newer first, so this tree's own crates always build from it; the
# dependencies' artifacts stay cached.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/build/target,id=target-$TARGETPLATFORM \
    find . -path ./target -prune -o -type f -exec touch {} + \
    && xx-cargo build --release --locked -p miner-server \
    && xx-verify --static "target/$(xx-cargo --print-target-triple)/release/kick-miner" \
    && cp "target/$(xx-cargo --print-target-triple)/release/kick-miner" /kick-miner

FROM scratch AS runner

LABEL org.opencontainers.image.source="https://github.com/SunkwiBOT/kick-miner" \
      org.opencontainers.image.licenses="AGPL-3.0-only" \
      org.opencontainers.image.title="Kick Miner"

COPY --from=build /kick-miner /kick-miner

COPY LICENSE THIRD_PARTY_LICENSES.md /licenses/

COPY --from=build /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/ca-certificates.crt

COPY --from=build --chown=65532:65532 /build/miner-server/empty /data

ENV HOST=0.0.0.0 \
    PORT=8080 \
    DATA_DIR=/data \
    MINER_CONTAINER=docker

USER 65532:65532

EXPOSE 8080

VOLUME ["/data"]

HEALTHCHECK --interval=60s --timeout=5s --start-period=15s --retries=3 \
    CMD ["/kick-miner", "healthcheck"]

ENTRYPOINT ["/kick-miner"]
