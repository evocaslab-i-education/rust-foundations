//! The walking skeleton of the capstone example: one action, from the words to the answer.
//!
//! Run it with `cargo run -p capstone --example skeleton -- lend drill Ira`.

use std::env;

/// What the user asks for.
#[derive(Debug, PartialEq)]
enum Request {
    Lend { thing: String, to: String },
}

/// From words to a request: the only place that looks at raw input.
fn parse(args: &[&str]) -> Option<Request> {
    match args {
        ["lend", thing, to] => Some(Request::Lend {
            thing: thing.to_string(),
            to: to.to_string(),
        }),
        _ => None,
    }
}

/// The rules. No terminal here.
fn apply(request: &Request) -> String {
    match request {
        Request::Lend { thing, to } => format!("{thing} is with {to} now"),
    }
}

/// One whole use.
fn run(args: &[&str]) -> String {
    match parse(args) {
        Some(request) => apply(&request),
        None => "usage: lend <thing> <to>".to_string(),
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    println!("{}", run(&args));
}

#[cfg(test)]
mod tests {
    use super::run;

    #[test]
    fn a_whole_use() {
        assert_eq!(run(&["lend", "drill", "Ira"]), "drill is with Ira now");
        assert_eq!(run(&["lend"]), "usage: lend <thing> <to>");
    }
}
