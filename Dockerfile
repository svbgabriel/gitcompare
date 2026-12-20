# syntax=docker/dockerfile:1

FROM rust:1-slim AS build
ARG TRUNK_VERSION=0.22.2
ARG TARGETARCH
WORKDIR /app

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/*

# Binário pré-compilado do Trunk (evita compilá-lo na imagem).
RUN case "$TARGETARCH" in \
        amd64) arch=x86_64 ;; \
        arm64) arch=aarch64 ;; \
        *) echo "arquitetura não suportada: $TARGETARCH" >&2; exit 1 ;; \
    esac \
    && curl -fsSL "https://github.com/trunk-rs/trunk/releases/download/v${TRUNK_VERSION}/trunk-${arch}-unknown-linux-gnu.tar.gz" \
        | tar -xz -C /usr/local/bin trunk

# Compila as dependências numa camada própria para aproveitar o cache.
COPY rust-toolchain.toml Cargo.toml Cargo.lock ./
RUN mkdir src \
    && echo 'fn main() {}' > src/main.rs \
    && cargo build --release --target wasm32-unknown-unknown \
    && rm -rf src

COPY index.html styles.css Trunk.toml ./
COPY assets assets
COPY src src
RUN touch src/main.rs && trunk build --release

FROM nginxinc/nginx-unprivileged:stable-alpine
COPY --from=build /app/dist /usr/share/nginx/html
EXPOSE 8080
