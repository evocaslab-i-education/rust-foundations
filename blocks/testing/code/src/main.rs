//! Examples of the testing block: run them with `cargo run -p testing`.

/// Whether a year is a leap year: a small pure function that is easy to test.
fn is_leap(year: u32) -> bool {
    year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
}

/// A boundary to the outside world, behind a trait.
trait Mailer {
    fn send(&mut self, to: &str, subject: &str);
}

/// The real implementation would talk to an email server; this one only prints.
struct ConsoleMailer;

impl Mailer for ConsoleMailer {
    fn send(&mut self, to: &str, subject: &str) {
        println!("email to {to}: {subject}");
    }
}

/// The logic depends on the trait, so a test can pass a fake.
fn welcome(name: &str, address: &str, mailer: &mut impl Mailer) -> bool {
    if !address.contains('@') {
        return false;
    }
    mailer.send(address, &format!("Welcome, {name}"));
    true
}

/// Text that depends on a Cargo feature.
fn banner() -> &'static str {
    if cfg!(feature = "verbose") {
        "testing examples (verbose)"
    } else {
        "testing examples"
    }
}

fn main() {
    println!("{}", banner());
    println!("2000 is leap: {}", is_leap(2000));
    welcome("Oksana", "oksana@example.org", &mut ConsoleMailer);
    println!("{} °C is {} °F", 100, testing::celsius_to_fahrenheit(100));
}

#[cfg(test)]
mod tests {
    use super::{Mailer, banner, is_leap, welcome};

    /// A fake that records what the code under test asked for.
    #[derive(Default)]
    struct FakeMailer {
        sent: Vec<(String, String)>,
    }

    impl Mailer for FakeMailer {
        fn send(&mut self, to: &str, subject: &str) {
            self.sent.push((to.to_owned(), subject.to_owned()));
        }
    }

    /// A table test: each row is one case, the message says which row failed.
    #[test]
    fn leap_years() {
        let cases = [(2000, true), (1900, false), (2024, true), (2025, false)];
        for (year, expected) in cases {
            assert_eq!(is_leap(year), expected, "year {year}");
        }
    }

    #[test]
    fn welcome_sends_one_email() {
        let mut mailer = FakeMailer::default();
        assert!(welcome("Ira", "ira@example.org", &mut mailer));
        assert_eq!(
            mailer.sent,
            [(
                String::from("ira@example.org"),
                String::from("Welcome, Ira")
            )]
        );
    }

    #[test]
    fn welcome_refuses_a_bad_address() {
        let mut mailer = FakeMailer::default();
        assert!(!welcome("Ira", "nowhere", &mut mailer));
        assert_eq!(mailer.sent, Vec::new());
    }

    #[test]
    fn banner_follows_the_feature() {
        assert_eq!(banner().contains("verbose"), cfg!(feature = "verbose"));
    }

    /// A test may return a `Result`, so `?` works in it.
    #[test]
    fn parsing_a_year() -> Result<(), std::num::ParseIntError> {
        let year: u32 = "2024".parse()?;
        assert!(is_leap(year));
        Ok(())
    }

    /// A test of a panic.
    #[test]
    #[should_panic(expected = "divide by zero")]
    fn division_by_zero_panics() {
        let zero = std::hint::black_box(0_u32);
        let _ = 1 / zero;
    }

    /// The idea of a property test: check a rule on many generated inputs.
    #[test]
    fn leap_years_repeat_every_400_years() {
        for year in 1..3000 {
            assert_eq!(is_leap(year), is_leap(year + 400), "year {year}");
        }
    }
}
