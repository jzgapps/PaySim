# syntax=docker/dockerfile:1
FROM rust:1.100-slim AS builder
WORKDIR /build
RUN apt-get update && apt-get install -y --no-install-recommends \
        pkg-config libssl-dev && rm -rf /var/lib/apt/lists/*
COPY . .
RUN cargo build --release --manifest-path api/Cargo.toml --bin payapi

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends \
        ca-certificates libssl3 && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=builder /build/api/target/release/payapi /app/payapi
ENV PORT=8080
EXPOSE 8080
CMD ["./payapi"]
