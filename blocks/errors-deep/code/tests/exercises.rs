//! Tests of the exercises. They are ignored until you solve them: `cargo test -p errors-deep -- --ignored`.

use std::error::Error;
use std::fs;
use std::path::PathBuf;

use errors_deep::{
    Config, ConfigError, PortError, error_chain, exit_code, load_config, parse_config, parse_port,
    sum_lines,
};

/// A file in the temporary folder that no other test run uses.
fn temporary(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("errors-deep-{}-{name}", std::process::id()))
}

#[test]
#[ignore = "exercise"]
fn exercise_1_parse_port() {
    assert_eq!(parse_port(" 8080 "), Ok(8080));
    assert_eq!(parse_port("  "), Err(PortError::Empty));
    assert_eq!(parse_port("0"), Err(PortError::Zero));
    for bad in ["x", "-1", "65536", "8 0"] {
        assert!(
            matches!(parse_port(bad), Err(PortError::NotANumber(_))),
            "{bad:?}"
        );
    }
}

#[test]
#[ignore = "exercise"]
fn exercise_2_source() {
    let cause = "x".parse::<u16>().map_err(PortError::NotANumber);
    let source = cause.as_ref().err().and_then(Error::source);
    assert_eq!(
        source.map(ToString::to_string),
        Some(String::from("invalid digit found in string"))
    );
    assert!(PortError::Empty.source().is_none());
    assert!(PortError::Zero.source().is_none());
}

#[test]
#[ignore = "exercise"]
fn exercise_3_sum_lines() {
    assert_eq!(sum_lines("1\n 2 \n\n-3\n40").map_err(|e| e.line), Ok(40));
    assert_eq!(sum_lines("").map_err(|e| e.line), Ok(0));
    assert_eq!(sum_lines("1\n\ntwo\nx").map_err(|e| e.line), Err(3));
}

#[test]
#[ignore = "exercise"]
fn exercise_4_error_chain() {
    #[derive(Debug, thiserror::Error)]
    #[error("outer")]
    struct Outer(#[source] ConfigError);

    let error = ConfigError::Port(PortError::Empty);
    assert_eq!(error_chain(&error), "bad port: the port is empty");
    assert_eq!(
        error_chain(&Outer(error)),
        "outer: bad port: the port is empty"
    );
    let single = ConfigError::Missing("port");
    assert_eq!(error_chain(&single), "the key `port` is missing");
}

#[test]
#[ignore = "exercise"]
fn exercise_5_parse_config() {
    let text = "name = web\n\ncolor=red\nport = 80\n";
    assert_eq!(
        parse_config(text),
        Ok(Config {
            name: String::from("web"),
            port: 80,
        })
    );
    assert_eq!(
        parse_config("port=1").map(|config| config.name),
        Ok(String::from("app"))
    );
    assert_eq!(parse_config("port=1\noops"), Err(ConfigError::BadLine(2)));
    assert_eq!(parse_config("port=1\n\noops"), Err(ConfigError::BadLine(3)));
    assert_eq!(parse_config("name=x"), Err(ConfigError::Missing("port")));
    assert_eq!(
        parse_config("port=0"),
        Err(ConfigError::Port(PortError::Zero))
    );
}

#[test]
#[ignore = "exercise"]
fn exercise_6_load_config() {
    let good = temporary("good");
    let bad = temporary("bad");
    assert!(fs::write(&good, "port=9").is_ok());
    assert!(fs::write(&bad, "nonsense").is_ok());

    assert!(load_config(&good).is_ok_and(|config| config.port == 9));

    let message = load_config(&bad).map_err(|error| format!("{error:#}"));
    assert_eq!(
        message,
        Err(format!(
            "invalid settings in {}: line 1 has no `=`",
            bad.display()
        ))
    );

    let missing = temporary("missing");
    let context = load_config(&missing).map_err(|error| error.to_string());
    assert_eq!(context, Err(format!("cannot read {}", missing.display())));

    // Best effort: leftovers in the temporary folder do not matter.
    let _ = fs::remove_file(good);
    let _ = fs::remove_file(bad);
}

#[test]
#[ignore = "exercise"]
fn exercise_7_exit_code() {
    let missing = load_config(&temporary("nowhere")).map_err(|error| exit_code(&error));
    assert_eq!(missing, Err(66));
    let wrong = anyhow::Error::new(ConfigError::Missing("port")).context("invalid settings");
    assert_eq!(exit_code(&wrong), 2);
    assert_eq!(exit_code(&anyhow::anyhow!("something else")), 1);
    let denied = std::io::Error::from(std::io::ErrorKind::PermissionDenied);
    let denied = anyhow::Error::new(denied).context("cannot read");
    assert_eq!(exit_code(&denied), 1);
}
