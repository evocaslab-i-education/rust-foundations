//! Example of the capstone block: a "walking skeleton", the smallest program that works end to end.
//!
//! `cargo run -p capstone`, then type `add 5`, `add 7`, `total` and press Ctrl+D (Ctrl+Z and Enter
//! on Windows). Or `printf 'add 5\ntotal\n' | cargo run -p capstone`.
//!
//! The rules are in pure functions; input and output are passed in, so tests need no terminal.

use std::io::{self, BufRead, Write};

/// What the user asks for.
#[derive(Debug, PartialEq, Eq)]
enum Request {
    Add(i64),
    Total,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
enum InputError {
    #[error("unknown command: {0}")]
    Unknown(String),
    #[error("add needs a whole number")]
    Number,
}

/// Text to a typed request: the only place that looks at raw input.
fn parse(line: &str) -> Result<Request, InputError> {
    match line.split_once(' ') {
        Some(("add", number)) => number
            .trim()
            .parse()
            .map(Request::Add)
            .map_err(|_| InputError::Number),
        None if line == "total" => Ok(Request::Total),
        _ => Err(InputError::Unknown(line.to_owned())),
    }
}

/// The rules of the program, with no input or output.
fn apply(total: &mut i64, request: &Request) -> String {
    match *request {
        Request::Add(number) => {
            *total = total.saturating_add(number);
            String::from("ok")
        }
        Request::Total => format!("total {total}"),
    }
}

/// The shell: read lines, answer each. A bad line is reported and the program goes on.
fn run(input: impl BufRead, mut output: impl Write) -> io::Result<()> {
    let mut total = 0;
    for line in input.lines() {
        let line = line?;
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        match parse(line) {
            Ok(request) => writeln!(output, "{}", apply(&mut total, &request))?,
            Err(error) => writeln!(output, "error: {error}")?,
        }
    }
    Ok(())
}

fn main() -> io::Result<()> {
    run(io::stdin().lock(), io::stdout().lock())
}

#[cfg(test)]
mod tests {
    use super::{InputError, Request, parse, run};

    #[test]
    fn lines_become_requests() {
        assert_eq!(parse("add 5"), Ok(Request::Add(5)));
        assert_eq!(parse("total"), Ok(Request::Total));
        assert_eq!(parse("add x"), Err(InputError::Number));
        assert_eq!(parse("sum"), Err(InputError::Unknown("sum".into())));
    }

    #[test]
    fn a_whole_session_works() {
        let mut output = Vec::new();
        run("add 5\n\nadd -2\nnope\ntotal\n".as_bytes(), &mut output).unwrap();
        assert_eq!(
            String::from_utf8(output).unwrap(),
            "ok\nok\nerror: unknown command: nope\ntotal 3\n"
        );
    }
}
