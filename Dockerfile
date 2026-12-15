# syntax=docker/dockerfile:1
# Production image for the `app` binary (serve + migrate).
# Build: make docker-build   Run: docker compose --profile app up

ARG RUST_VERSION=1.97

# ---- 1. plan: list dependencies so they cache separately from our code ----
FROM rust:${RUST_VERSION}-bookworm AS chef
RUN cargo install cargo-chef --locked
WORKDIR /build

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

# ---- 2. build: dependencies first (cached), then the app ----
FROM chef AS builder
COPY --from=planner /build/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json
COPY . .
RUN cargo build --release --locked --bin app

# ---- 3. run: tiny image, no shell, non-root, CA certs included ----
FROM gcr.io/distroless/cc-debian12:nonroot
COPY --from=builder /build/target/release/app /usr/local/bin/app
ENV HTTP__HOST=0.0.0.0 \
    HTTP__PORT=8080 \
    LOG__JSON=true
EXPOSE 8080
USER nonroot
ENTRYPOINT ["/usr/local/bin/app"]
CMD ["serve"]
