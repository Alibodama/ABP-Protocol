# Build a minimal ABP TCP node image.
# This image contains the CLI server only; it is not a system-wide VPN.
FROM rust:1.85-bookworm AS builder

WORKDIR /src
COPY . .
RUN cargo build --locked --release -p abp-node --bin abp-server

FROM debian:bookworm-slim AS runtime
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --home /nonexistent --shell /usr/sbin/nologin abp
COPY --from=builder /src/target/release/abp-server /usr/local/bin/abp-server
USER abp:abp
EXPOSE 8443/tcp
ENTRYPOINT ["/usr/local/bin/abp-server"]
