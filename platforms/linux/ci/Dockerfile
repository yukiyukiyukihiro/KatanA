FROM rust:slim

ARG KATANA_RUST_TOOLCHAIN=stable
RUN rustup toolchain install "$KATANA_RUST_TOOLCHAIN" --profile minimal --no-self-update && \
    rustup default "$KATANA_RUST_TOOLCHAIN"

# Install required dependencies for Katana Linux
RUN apt-get update && apt-get install -y \
    libxcb-render0-dev \
    libxcb-shape0-dev \
    libxcb-xfixes0-dev \
    libxkbcommon-dev \
    libssl-dev \
    libfreetype-dev \
    libfontconfig-dev \
    gcc \
    g++ \
    lld \
    pkg-config \
    libdbus-1-dev \
    fonts-dejavu-core \
    fonts-noto-cjk \
    fonts-noto-color-emoji \
    curl \
    ca-certificates \
    python3 \
    procps \
    && rm -rf /var/lib/apt/lists/*

RUN cargo install cargo-sweep --version 0.8.0 --locked
RUN set -eu; \
    case "$(uname -m)" in \
      aarch64) sum=1fbb6f1e11cd2ffff123b448c45d4b436f79f308a7134a9f1bfb3f1138109007 ;; \
      x86_64) sum=14a7dbbc66390341a5107c442d01e2c79b384d9730eaa5e480c7fbb75133fecb ;; \
      *) echo "Unsupported architecture" >&2; exit 1 ;; \
    esac; \
    asset="sccache-v0.23.0-$(uname -m)-unknown-linux-musl"; \
    curl -fsSL --retry 3 "https://github.com/mozilla/sccache/releases/download/v0.23.0/$asset.tar.gz" -o /tmp/cache.tgz; \
    echo "$sum  /tmp/cache.tgz" | sha256sum --check -; \
    tar -xzf /tmp/cache.tgz -C /usr/local/cargo/bin --strip-components=1 "$asset/sccache"; \
    rm /tmp/cache.tgz; \
    sccache --version; flock --version

WORKDIR /app
CMD cargo sweep --time 7 --dry-run && cargo test --workspace
