# Your service in a container

> **You need first:** [A service for real users](../service/en.md).

Your service runs on your computer, because everything it needs happens to be there: Rust, the right versions, the settings.
Another machine has none of that. A *container image* is one package with the program and all it needs, and nothing else.

**In short:** one stage compiles, a second one gets only the finished program. It runs as an ordinary user, its data lives outside
the container, and Docker can ask it how it is.

**New here:** `Dockerfile`, stages, `.dockerignore`, ports, volumes, `HEALTHCHECK`.

This block is optional. Take it when your service has to run on another machine. You need Docker; check with `docker version`
that both a client and a server answer. The first build downloads about 350 MB and takes several minutes.

## 1. Run it

Build the image in the root folder of the course. The dot at the end belongs to the command:

```bash
docker build -f blocks/container/code/Dockerfile -t meterbook .
```

Import readings into a *volume*, a store with the name `meterbook-data`, and start the service:

```bash
docker run --rm -v meterbook-data:/data -v "$PWD/blocks/container/code/data/readings.txt:/readings.txt:ro" meterbook import /readings.txt
docker run -d --name meterbook -p 127.0.0.1:3000:3000 -v meterbook-data:/data meterbook
```

```bash
curl http://127.0.0.1:3000/report
docker ps --filter name=meterbook
docker logs meterbook
```

After a few seconds `docker ps` says `(healthy)`. The log is the one you know: one JSON object per line.

## 2. Predict

Write down your answers, then try it:

1. `docker rm -f meterbook` deletes the container. If you start a new one with the same command, are the readings still there?
2. And if you leave out `-v meterbook-data:/data`?
3. You want to look around inside: `docker exec -it meterbook sh`. What will you see?

<details>
<summary>The answers</summary>

1. Yes. The readings are in the volume, and the volume belongs to no container.
2. No: `nothing to compare yet`. Without a volume the file is written into the container and is gone with it.
3. An error. There is no shell in this image:

```text
exec: "sh": executable file not found in $PATH
```

</details>

## 3. Build

Now for your own `meterbook`. Both files go next to its `Cargo.toml`.

### Step 1: what the build may see

`docker build .` first hands the folder to Docker. Your folder also has a `target` with gigabytes, a database, perhaps a file with
passwords. So `.dockerignore` first forbids everything and then allows what is needed:

```dockerignore
# Nothing goes into the build, except what is listed with `!`.
*
!Cargo.toml
!Cargo.lock
!build.rs
!src
!migrations
```

### Step 2: two stages

The file is called `Dockerfile`. Its first half:

```dockerfile
# Stage 1: the Rust tools compile the server. Nothing of this stage reaches the finished image.
FROM rust:1.100-slim-trixie@sha256:bdf548b9314415469f081d13981d641e7720fb716ca288af2006993cdf8fd819 AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock build.rs ./
COPY src ./src
COPY migrations ./migrations
# The cache mounts keep downloads and compiled crates between builds, outside the image.
# The folder /src/target is gone after this step, so the program is copied out of it.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked --bin server \
    && install -D target/release/server /out/server \
    && mkdir /out/data
```

- `FROM` begins a stage: an image to start from. After the colon stands a *tag*, and somebody can point it to something else tomorrow.
  `@sha256:...` is the digest of the image and always means the same one. Raise it on purpose, or let a tool suggest it.
- `RUN` runs a command during the build, `COPY` brings files in.
- `--locked` takes exactly the versions of your `Cargo.lock`, or stops.
- Without the cache mounts every small change would compile all the crates anew.

### Step 3: only the finished program

```dockerfile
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
```

- **A new `FROM` begins with nothing of the first stage.** `COPY --from=build` brings only the program and an empty folder. The
  finished image has 14 MB to download and 54 MB on disk; the Rust tools alone would add 300 MB to every download.
- The image is *distroless*: no shell and no package manager. There is less to update, and an intruder finds no tools.
- `USER nonroot`: if somebody breaks into your program, they are not the administrator of the container. Such a user may not write
  everywhere, and that is why `/data` belongs to it.
- `ENTRYPOINT` is the program, `CMD` its arguments if you give none. So `docker run meterbook import ...` works too.
- `EXPOSE` only documents the port. `-p` opens it.

**Why `0.0.0.0`?** A container has its own network, and its own `127.0.0.1`. What comes from outside through `-p` does not arrive
there. So inside the service listens on `0.0.0.0`, and outside `-p 127.0.0.1:3000:3000` decides that only your machine gets in.

[From your code to a running container](pictures.yaml#stages)

### Step 4: build and start

```bash
docker build -t meterbook .
docker run -d --name meterbook -p 127.0.0.1:3000:3000 -v meterbook-data:/data meterbook
docker stop meterbook
docker logs meterbook
```

(`docker rm -f meterbook` first if the one from section 1 is still running.) The last lines say `stopping` and `stopped`:
`docker stop` sends `SIGTERM`, and your clean stop works here too.

Every ten seconds `HEALTHCHECK` runs `server healthcheck` *inside* the container. The exit code counts: 0 healthy, 1 not. `curl`
does not exist there, and now it pays off that your program can ask itself. Docker on its own only shows the result; other
systems replace a container that stays unhealthy.

> A meal kit arrives in one box: just what you need for this dish, measured, with the recipe on top. The kitchen in which the box was packed,
> with its knives and scales, stays where it is (the first stage). Any stove will do. Where the picture breaks: you use up a
> box once. From one image you can start a hundred containers, and all of them are alike. What they write is not in the box: for
> that you need the volume.

## 4. Break it

**Listen on the wrong address.**

```bash
docker rm -f meterbook
docker run -d --name meterbook -e METERBOOK__ADDRESS=127.0.0.1:3000 -p 127.0.0.1:3000:3000 meterbook
curl http://127.0.0.1:3000/report
```

```text
curl: (56) Recv failure: Connection reset by peer
```

And yet `docker ps` says after a while: `Up 14 seconds (healthy)`. The check runs inside, where `127.0.0.1` is the service itself. So a
healthy container only says that the program is well, and not that anybody can reach it. Ask once from outside as well.

**Write the `ENTRYPOINT` without a list.** Replace the last two lines with `ENTRYPOINT server serve`, build and start it without `-d`:

```text
exec: "/bin/sh": stat /bin/sh: no such file or directory
```

Without brackets Docker starts `/bin/sh -c "server serve"`, and here there is no shell. In an image that has one the mistake is
worse, because you do not see it: the shell gets `SIGTERM` and does not pass it on. Then every stop takes ten seconds and ends
with `SIGKILL`.

## Short rules

- Two stages: one compiles, the finished one gets the program.
- `.dockerignore` forbids everything and then allows single files.
- Fix images by digest, crates by `Cargo.lock` and `--locked`.
- Not root. No shell if you do not need one.
- What has to survive goes into a volume.
- `ENTRYPOINT` and `CMD` as lists.
- **No secrets in the image**, neither with `ENV` nor with `ARG`: whoever has the image can read them. Give them to the container when it
  starts.
- `-p 127.0.0.1:3000:3000` for your machine; a bare `-p 3000:3000` opens the port to the whole network.

## 5. Your turn

Six tasks in [`code/src/lib.rs`](code/src/lib.rs): you write an inspector that reads a Dockerfile. Which part becomes the image? Is
it fixed, does it run as root, does it get `SIGTERM`, does it give away secrets? You need no Docker for this.

```bash
cargo test -p container -- --ignored
```

To check your own `Dockerfile` as well, add a test in [`code/tests/exercises.rs`](code/tests/exercises.rs) that reads the
file with `std::fs::read_to_string` and calls `runs_as_root`, `gets_sigterm` and `secrets` on it. Stuck? There are
[hints](hints.en.md); open one at a time.

At the end, clean up. The second command deletes the readings in the volume:

```bash
docker rm -f meterbook
docker volume rm meterbook-data
```

## 6. Check yourself

[Self-check](self-check.en.md).

## 7. Go deeper

- An image is built for one kind of processor. A small ARM computer needs its own: `docker build --platform linux/arm64`.
- When the build itself needs a secret, for example for a private registry, use `RUN --mount=type=secret`. It leaves nothing in the image.
