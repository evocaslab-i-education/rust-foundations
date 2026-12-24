# Build from the repository root (the crate is a member of the workspace):
#   docker build -f blocks/service/code/Dockerfile -t ticket-queue .

# Stage 1: the Rust toolchain compiles. Nothing of it reaches the final image.
# The tag fixes the compiler version: raise it on purpose.
FROM rust:1.100-slim-trixie@sha256:bdf548b9314415469f081d13981d641e7720fb716ca288af2006993cdf8fd819 AS build
WORKDIR /src
COPY . .
# Cache mounts keep cargo's downloads and build output on your machine between builds, outside the image.
# Cargo trusts file times, so `touch` makes it rebuild our code from this copy; the dependencies stay cached.
# The last command copies the binary out, because the mounted `target` folder is gone after this step.
RUN --mount=type=cache,id=ticket-queue-cargo-registry,target=/usr/local/cargo/registry \
    --mount=type=cache,id=ticket-queue-cargo-git,target=/usr/local/cargo/git \
    --mount=type=cache,id=ticket-queue-cargo-target,target=/target,sharing=locked \
    find . -type f -exec touch {} + \
    && CARGO_TARGET_DIR=/target cargo build --release --locked -p service \
    && install -D /target/release/service /out/service

# Stage 2: the same Debian release as the build stage, so the C library matches.
FROM debian:trixie-slim@sha256:faa19aad47c2bab02ff384beff2e98af8a452d6a089015a639b502e123d48979
RUN useradd --system --no-create-home app
COPY --from=build /out/service /usr/local/bin/service
USER app
ENV BIND_ADDR=0.0.0.0:3000
EXPOSE 3000
# The exec form: the service is process 1 and receives SIGTERM from `docker stop`.
ENTRYPOINT ["service", "serve"]
