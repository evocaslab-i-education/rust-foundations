# Build from the repository root (the crate is a member of the workspace):
#   docker build -f blocks/service/code/Dockerfile -t seat-booking .

# Stage 1: the Rust toolchain compiles. Nothing of it reaches the final image.
# The tag fixes the compiler version: raise it on purpose.
FROM rust:1.100-slim-trixie@sha256:bdf548b9314415469f081d13981d641e7720fb716ca288af2006993cdf8fd819 AS build
WORKDIR /src
# Copy only what the build reads: the workspace manifest, the lock file and the crates.
COPY Cargo.toml Cargo.lock ./
COPY blocks ./blocks
# Cache mounts keep cargo's downloads and build output on your machine between builds, outside the image.
# Cargo trusts file times, so `touch` makes it rebuild our code from this copy; the dependencies stay cached.
# The last command copies the binary out, because the mounted `target` folder is gone after this step.
RUN --mount=type=cache,id=seat-booking-cargo-registry,target=/usr/local/cargo/registry \
    --mount=type=cache,id=seat-booking-cargo-git,target=/usr/local/cargo/git \
    --mount=type=cache,id=seat-booking-cargo-target,target=/target,sharing=locked \
    find . -type f -exec touch {} + \
    && CARGO_TARGET_DIR=/target cargo build --release --locked -p service \
    && install -D /target/release/service /out/service

# Stage 2: a distroless image: the C library and the certificates, no shell and no package manager.
# It is the same Debian release as the build stage, so the C library matches. Its user is not root.
FROM gcr.io/distroless/cc-debian13:nonroot@sha256:147226966a55b5d45e282d5c504872f2b0abcc2ef2a3a7eba44f8e175f872bdd
COPY --from=build /out/service /usr/local/bin/service
ENV BOOKINGS__BIND_ADDR=0.0.0.0:3000
EXPOSE 3000
# There is no `curl` in the image, so the program checks itself. The list form needs no shell.
HEALTHCHECK --interval=10s --timeout=3s --start-period=5s CMD ["service", "healthcheck"]
# The exec form: the service is process 1 and receives SIGTERM from `docker stop`.
ENTRYPOINT ["service", "serve"]
