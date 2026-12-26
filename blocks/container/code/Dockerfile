# Build it from the root of the repository:
#   docker build -f blocks/container/code/Dockerfile -t meterbook .

# Stage 1: the Rust tools compile the server. Nothing of this stage reaches the finished image.
FROM rust:1.100-slim-trixie@sha256:bdf548b9314415469f081d13981d641e7720fb716ca288af2006993cdf8fd819 AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY blocks ./blocks
# The cache mounts keep downloads and compiled crates between builds, outside the image.
# The folder /src/target is gone after this step, so the program is copied out of it.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked -p container \
    && install -D target/release/container /out/server \
    && mkdir /out/data

# Stage 2: a C library, certificates and our program. No shell, no package manager.
FROM gcr.io/distroless/cc-debian13:nonroot@sha256:147226966a55b5d45e282d5c504872f2b0abcc2ef2a3a7eba44f8e175f872bdd
COPY --from=build /out/server /usr/local/bin/server
# The folder for the database belongs to the user of the service.
COPY --from=build --chown=nonroot:nonroot /out/data /data
ENV METERBOOK__ADDRESS=0.0.0.0:3000 METERBOOK__DATABASE=/data/readings.db
USER nonroot
EXPOSE 3000
HEALTHCHECK --interval=10s --timeout=3s --start-period=5s CMD ["server", "healthcheck"]
ENTRYPOINT ["server"]
CMD ["serve"]
