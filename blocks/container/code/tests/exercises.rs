//! Tests of the exercises. They are ignored until you solve them: `cargo test -p container -- --ignored`.

use container::{finished_stage, gets_sigterm, health_exit_code, is_pinned, runs_as_root, secrets};

const TWO_STAGES: &str = "\
FROM rust:1 AS build
USER root
ENTRYPOINT cargo run
# FROM here on it is small
FROM debian:13
COPY --from=build /app /app
USER app
ENTRYPOINT [\"/app\"]
";

#[test]
#[ignore = "exercise"]
fn exercise_1_finished_stage() {
    let stage = finished_stage(TWO_STAGES).expect("a stage");
    assert!(stage.starts_with("FROM debian:13\n"), "{stage}");
    assert!(stage.ends_with("ENTRYPOINT [\"/app\"]\n"), "{stage}");
    assert_eq!(finished_stage("FROM scratch"), Some("FROM scratch"));
    let comment = "FROM debian:13\n# not a stage: FROM rust\nCOPY FROM /x\n";
    assert_eq!(finished_stage(comment), Some(comment));
    assert_eq!(finished_stage("USER app\n"), None);
}

#[test]
#[ignore = "exercise"]
fn exercise_2_is_pinned() {
    let digest = "0123456789abcdef".repeat(4);
    for good in [
        format!("FROM rust@sha256:{digest}"),
        format!("FROM rust:1.100-slim@sha256:{digest} AS build"),
        format!("FROM --platform=linux/amd64 rust:1@sha256:{digest}"),
    ] {
        assert!(is_pinned(&good), "{good}");
    }
    for bad in [
        "FROM rust".to_string(),
        "FROM rust:1.100.1-slim AS build".to_string(),
        format!("FROM rust@sha256:{}", &digest[1..]),
        format!("FROM rust@sha256:{}z", &digest[1..]),
        format!("FROM rust:1 AS x@sha256:{digest}"),
    ] {
        assert!(!is_pinned(&bad), "{bad}");
    }
}

#[test]
#[ignore = "exercise"]
fn exercise_3_runs_as_root() {
    assert!(!runs_as_root(TWO_STAGES));
    assert!(runs_as_root("FROM a\nUSER app\nFROM b\n"), "another stage");
    assert!(runs_as_root("FROM a\nUSER app\nUSER root\n"), "the last");
    assert!(!runs_as_root("FROM a\nUSER root\nRUN x\nUSER 1000:0\n"));
    assert!(!runs_as_root("FROM a\nUSER rooter\n"));
    for root in ["root", "0", "0:0", "root:app"] {
        assert!(runs_as_root(&format!("FROM a\nUSER {root}\n")), "{root}");
    }
}

#[test]
#[ignore = "exercise"]
fn exercise_4_gets_sigterm() {
    assert!(gets_sigterm(TWO_STAGES));
    assert!(gets_sigterm("FROM a\nENTRYPOINT [\"/push\", \"sh\"]\n"));
    for bad in [
        "/app serve",
        "[\"sh\", \"-c\", \"/app serve\"]",
        "[\"/bin/sh\", \"-c\", \"/app\"]",
        "[ \"/usr/bin/bash\", \"start.sh\" ]",
    ] {
        let file = format!("FROM a\nENTRYPOINT [\"/app\"]\nENTRYPOINT {bad}\n");
        assert!(!gets_sigterm(&file), "{bad}");
    }
    assert!(!gets_sigterm("FROM a\nCOPY app /app\n"), "no ENTRYPOINT");
}

#[test]
#[ignore = "exercise"]
fn exercise_5_secrets() {
    let file = "\
FROM rust AS build
ARG REGISTRY_TOKEN
RUN echo PASSWORD=1
FROM debian
ENV DB_PASSWORD=a=b
ENV KEYBOARD=uk
ARG VERSION=1
ARG API_KEY_ID=7
";
    assert_eq!(
        secrets(file),
        ["REGISTRY_TOKEN", "DB_PASSWORD", "API_KEY_ID"]
    );
    assert_eq!(secrets(TWO_STAGES), [] as [&str; 0]);
}

#[test]
#[ignore = "exercise"]
fn exercise_6_health_exit_code() {
    assert_eq!(health_exit_code(Some("HTTP/1.1 200 OK")), 0);
    assert_eq!(health_exit_code(Some("HTTP/1.1 204")), 0);
    for bad in [
        "HTTP/1.1 503 Service Unavailable",
        "HTTP/1.1 404 Not Found 200",
        "HTTP/1.1",
        "",
    ] {
        assert_eq!(health_exit_code(Some(bad)), 1, "{bad}");
    }
    assert_eq!(health_exit_code(None), 1);
}
