FROM rust:1.85-slim-bookworm

# Install required system dependencies
RUN apt-get update && apt-get install -y --no-install-recommends \
    git \
    curl \
    build-essential \
    pkg-config \
    libssl-dev \
    ca-certificates \
    libdbus-1-3 \
    && rm -rf /var/lib/apt/lists/*

# Add WASM targets
RUN rustup target add wasm32-unknown-unknown wasm32v1-none

# Install Stellar CLI using the official installer script
RUN curl -fsSL https://github.com/stellar/stellar-cli/raw/main/install.sh | sh

# Add cargo bin path to environment
ENV PATH="/root/.cargo/bin:${PATH}"

WORKDIR /workspace

# Mount cache for cargo
ENV CARGO_HOME=/cargo-cache
