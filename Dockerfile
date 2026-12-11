# syntax=docker/dockerfile:1

# ---- Build: a fully static musl binary (migrations are compiled into it) ----
# The static binary needs no libc at run time, so the runtime image can be distroless: no shell
# or package manager, so no OS-package CVEs ship. This stage is thrown away after the build.
FROM rust:1.100-slim-trixie AS builder

RUN apt-get update \
    && apt-get install -y --no-install-recommends musl-tools \
    && rm -rf /var/lib/apt/lists/* \
    && rustup target add x86_64-unknown-linux-musl

WORKDIR /app
COPY . .

# Cache mounts keep the crate registry and build artifacts between builds, so only changed
# code recompiles. The binary is copied out because the target cache isn't part of the image.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release --locked --target x86_64-unknown-linux-musl \
    && cp target/x86_64-unknown-linux-musl/release/laravel-rust-api /usr/local/bin/laravel-rust-api

# ---- Runtime: the binary, the directories it reads, CA certificates, and a non-root user ----
FROM gcr.io/distroless/static-debian13:nonroot

WORKDIR /app
COPY --from=builder /usr/local/bin/laravel-rust-api /usr/local/bin/laravel-rust-api
COPY --chown=nonroot:nonroot public ./public
COPY --chown=nonroot:nonroot storage ./storage

# Inside a container the server must listen on every interface, not 127.0.0.1.
ENV SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8000

EXPOSE 8000

# No arguments serves HTTP; pass a command to run it instead (e.g. `migrate --force`, `queue:work`).
ENTRYPOINT ["/usr/local/bin/laravel-rust-api"]
