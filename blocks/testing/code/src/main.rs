//! Meterbook on the command line: it gives the library the arguments and the real clock, and prints.
//!
//! Run it with `cargo run -p testing -- <file> [add <day or today> <value> [new] | cost <price>... | months]`.

use std::env;
use std::process::ExitCode;

use testing::meterbook::{Clock, describe, exit_code, run};

/// The clock of this computer.
struct SystemClock;

impl Clock for SystemClock {
    fn today(&self) -> String {
        jiff::ZonedDateTime::now().date().to_string()
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args, &SystemClock) {
        Ok(lines) => {
            for line in lines {
                println!("{line}");
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {}", describe(&error));
            ExitCode::from(exit_code(&error))
        }
    }
}
