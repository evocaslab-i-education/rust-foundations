//! Example of the capstone block: who has my things? A small program with all the parts a project needs.
//!
//! Run it with `cargo run -p capstone -- <file> lend <thing> <to> | back <thing> | list`.

use std::io;
use std::path::Path;
use std::process::ExitCode;
use std::{env, fs};

use serde::{Deserialize, Serialize};

/// A thing that somebody else has now.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Loan {
    thing: String,
    to: String,
}

/// What the user asks for.
#[derive(Debug, PartialEq)]
enum Request {
    Lend(Loan),
    Back(String),
    List,
}

/// Every way in which this program says no.
#[derive(Debug, thiserror::Error)]
enum AppError {
    #[error("usage: <file> lend <thing> <to> | back <thing> | list")]
    Usage,
    #[error("a name is empty")]
    EmptyName,
    #[error("{0} is out already: {1} has it")]
    AlreadyOut(String, String),
    #[error("{0} is not lent to anybody")]
    NotOut(String),
    #[error("{0}: {1}")]
    File(String, io::Error),
    #[error("{0} is damaged, nothing was changed: {1}")]
    Damaged(String, serde_json::Error),
}

/// Text from outside, checked: a name with something in it.
fn name(text: &str) -> Result<String, AppError> {
    let text = text.trim();
    if text.is_empty() {
        return Err(AppError::EmptyName);
    }
    Ok(text.to_string())
}

/// From words to a request: the only place that looks at raw input.
fn parse(args: &[&str]) -> Result<Request, AppError> {
    match args {
        ["lend", thing, to] => Ok(Request::Lend(Loan {
            thing: name(thing)?,
            to: name(to)?,
        })),
        ["back", thing] => Ok(Request::Back(name(thing)?)),
        ["list"] => Ok(Request::List),
        _ => Err(AppError::Usage),
    }
}

/// The rules. No file, no terminal: that is why they are easy to test.
fn apply(loans: &mut Vec<Loan>, request: Request) -> Result<Vec<String>, AppError> {
    match request {
        Request::Lend(new) => {
            if let Some(old) = loans.iter().find(|loan| loan.thing == new.thing) {
                return Err(AppError::AlreadyOut(new.thing, old.to.clone()));
            }
            let answer = format!("{} is with {} now", new.thing, new.to);
            loans.push(new);
            Ok(vec![answer])
        }
        Request::Back(thing) => {
            let Some(at) = loans.iter().position(|loan| loan.thing == thing) else {
                return Err(AppError::NotOut(thing));
            };
            let loan = loans.remove(at);
            Ok(vec![format!("{} is back from {}", loan.thing, loan.to)])
        }
        Request::List => Ok(loans
            .iter()
            .map(|loan| format!("{}: {}", loan.thing, loan.to))
            .collect()),
    }
}

/// Read the file. No file yet means: nothing is lent.
fn load(path: &str) -> Result<Vec<Loan>, AppError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(AppError::File(path.to_string(), error)),
    };
    serde_json::from_str(&text).map_err(|error| AppError::Damaged(path.to_string(), error))
}

/// Write a new file next to the old one, then let it take the old one's place.
fn save(path: &str, loans: &[Loan]) -> Result<(), AppError> {
    let failed = |error: io::Error| AppError::File(path.to_string(), error);
    let text = serde_json::to_string_pretty(loans).map_err(|error| failed(error.into()))?;
    let new = Path::new(path).with_added_extension("new");
    fs::write(&new, text).map_err(failed)?;
    fs::rename(&new, path).map_err(failed)
}

/// One whole use: check the words, read, apply the rules, write.
fn run(args: &[&str]) -> Result<Vec<String>, AppError> {
    let [path, words @ ..] = args else {
        return Err(AppError::Usage);
    };
    let request = parse(words)?;
    let changes = request != Request::List;
    let mut loans = load(path)?;
    let answer = apply(&mut loans, request)?;
    if changes {
        save(path, &loans)?;
    }
    Ok(answer)
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match run(&args) {
        Ok(lines) => {
            for line in lines {
                println!("{line}");
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::{env, fs, process};

    use super::{AppError, Loan, Request, apply, parse, run};

    fn loan(thing: &str, to: &str) -> Loan {
        Loan {
            thing: thing.into(),
            to: to.into(),
        }
    }

    #[test]
    fn a_thing_is_lent_once() {
        let mut loans = vec![loan("drill", "Ira")];
        let answer = apply(&mut loans, Request::Lend(loan("drill", "Oleh")));
        assert!(matches!(answer, Err(AppError::AlreadyOut(_, to)) if to == "Ira"));
        assert_eq!(loans, [loan("drill", "Ira")]);
    }

    #[test]
    fn only_what_is_out_comes_back() {
        let mut loans = vec![loan("drill", "Ira"), loan("tent", "Oleh")];
        assert!(apply(&mut loans, Request::Back("drill".into())).is_ok());
        assert_eq!(loans, [loan("tent", "Oleh")]);
        let again = apply(&mut loans, Request::Back("drill".into()));
        assert!(matches!(again, Err(AppError::NotOut(_))));
    }

    #[test]
    fn words_are_checked() {
        assert_eq!(
            parse(&["lend", " drill ", "Ira"]).unwrap(),
            Request::Lend(loan("drill", "Ira"))
        );
        assert!(matches!(
            parse(&["lend", "drill", " "]),
            Err(AppError::EmptyName)
        ));
        assert!(matches!(parse(&["lend", "drill"]), Err(AppError::Usage)));
        assert!(matches!(parse(&[]), Err(AppError::Usage)));
    }

    /// A file of its own for one test, removed at the end.
    struct TestFile(PathBuf);

    impl TestFile {
        fn new(name: &str) -> TestFile {
            TestFile(env::temp_dir().join(format!("capstone-{}-{name}.json", process::id())))
        }

        fn path(&self) -> &str {
            self.0.to_str().unwrap()
        }
    }

    impl Drop for TestFile {
        fn drop(&mut self) {
            // Best effort: leftovers in the temporary folder do not matter.
            let _ = fs::remove_file(&self.0);
        }
    }

    #[test]
    fn a_whole_use_survives_a_restart() {
        let file = TestFile::new("whole");
        assert_eq!(
            run(&[file.path(), "lend", "drill", "Ira"]).unwrap(),
            ["drill is with Ira now"]
        );
        assert_eq!(run(&[file.path(), "list"]).unwrap(), ["drill: Ira"]);
        assert_eq!(
            run(&[file.path(), "back", "drill"]).unwrap(),
            ["drill is back from Ira"]
        );
        assert_eq!(run(&[file.path(), "list"]).unwrap(), Vec::<String>::new());
    }

    #[test]
    fn a_list_writes_nothing() {
        let file = TestFile::new("list");
        assert_eq!(run(&[file.path(), "list"]).unwrap(), Vec::<String>::new());
        assert!(!file.0.exists());
    }

    #[test]
    fn a_directory_is_not_an_empty_list() {
        let folder = env::temp_dir();
        let answer = run(&[folder.to_str().unwrap(), "list"]);
        assert!(matches!(answer, Err(AppError::File(..))));
    }

    #[test]
    fn a_failed_write_is_an_error() {
        // No such folder: `load` sees an empty list, then `save` cannot write.
        let folder = env::temp_dir().join(format!("capstone-{}-missing", process::id()));
        let file = folder.join("loans.json");
        let answer = run(&[file.to_str().unwrap(), "lend", "drill", "Ira"]);
        assert!(matches!(answer, Err(AppError::File(..))));
    }

    #[test]
    fn a_damaged_file_stays_as_it_is() {
        let file = TestFile::new("damaged");
        fs::write(&file.0, "[{\"thing\": \"dri").unwrap();
        let answer = run(&[file.path(), "lend", "tent", "Oleh"]);
        assert!(matches!(answer, Err(AppError::Damaged(..))));
        assert_eq!(fs::read_to_string(&file.0).unwrap(), "[{\"thing\": \"dri");
    }
}
