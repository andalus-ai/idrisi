FROM rust:1-slim-bookworm AS builder
WORKDIR /app

COPY Cargo.toml rust-toolchain.toml ./
COPY crates/idrisi-api/Cargo.toml crates/idrisi-api/Cargo.toml
COPY crates/idrisi-api/src crates/idrisi-api/src
COPY crates/idrisi-api/migrations crates/idrisi-api/migrations
# Cargo resolves every workspace member even when building one selected package.
COPY crates/idrisi-ingestion/Cargo.toml crates/idrisi-ingestion/Cargo.toml
COPY crates/idrisi-ingestion/src crates/idrisi-ingestion/src
COPY crates/idrisi-catalog/Cargo.toml crates/idrisi-catalog/Cargo.toml
COPY crates/idrisi-catalog/src crates/idrisi-catalog/src
COPY crates/idrisi-jobs/Cargo.toml crates/idrisi-jobs/Cargo.toml
COPY crates/idrisi-jobs/src crates/idrisi-jobs/src

RUN cargo build --release -p idrisi-api -p idrisi-ingestion --bins

FROM debian:bookworm-slim AS runtime
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates osmium-tool osm2pgsql \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --create-home idrisi \
    && mkdir -p /var/lib/idrisi/ingestion /opt/idrisi/osm2pgsql \
    && chown -R idrisi:idrisi /var/lib/idrisi
COPY --from=builder /app/target/release/idrisi-api /usr/local/bin/idrisi-api
COPY --from=builder /app/target/release/idrisi-worker /usr/local/bin/idrisi-worker
COPY --from=builder /app/target/release/idrisi-publisher /usr/local/bin/idrisi-publisher
COPY infrastructure/osm2pgsql/bandung.lua /opt/idrisi/osm2pgsql/bandung.lua

USER 10001:10001
EXPOSE 8080
ENV IDRISI_API_BIND=0.0.0.0:8080
ENTRYPOINT ["/usr/local/bin/idrisi-api"]
