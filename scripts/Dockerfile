FROM rustlang/rust:nightly-bookworm AS builder

WORKDIR /workspace

RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock ./
COPY crates ./crates

RUN cargo fetch

ARG BUILD_MODE=release

RUN if [ "$BUILD_MODE" = "release" ]; then \
        cargo build --release --bin kurusty; \
    else \
        cargo build --bin kurusty; \
    fi

RUN if [ "$BUILD_MODE" = "release" ]; then \
        cp target/release/kurusty /kurusty; \
    else \
        cp target/debug/kurusty /kurusty; \
    fi

FROM scratch AS artifact
COPY --from=builder /kurusty /kurusty
