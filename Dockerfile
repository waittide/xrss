# syntax=docker/dockerfile:1.7

FROM node:22-bookworm-slim AS web-builder
WORKDIR /src
RUN corepack enable && corepack prepare pnpm@10 --activate
COPY web/package.json web/pnpm-lock.yaml web/
RUN pnpm --dir web install --frozen-lockfile
COPY web web
RUN pnpm --dir web run build:server

FROM rust:1-bookworm AS rust-builder
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY crates crates
COPY --from=web-builder /src/web/dist-server web/dist-server
RUN cargo build --release -p xrss --bin xrss --all-features

FROM debian:bookworm-slim AS runtime
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl tzdata \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 1000 --create-home --home-dir /data xrss

COPY --from=rust-builder /src/target/release/xrss /usr/local/bin/xrss

ENV XRSS_BIND=0.0.0.0:8092 \
    XRSS_DATA_DIR=/data

WORKDIR /data
VOLUME ["/data"]
EXPOSE 8092

USER xrss

HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
    CMD curl -fsS http://127.0.0.1:8092/api/v1/health >/dev/null || exit 1

ENTRYPOINT ["/usr/local/bin/xrss"]
CMD ["serve"]
