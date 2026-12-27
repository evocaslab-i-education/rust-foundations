//! A house with two flats: entries that borrow their text, and a price that belongs to both flats.
//!
//! Run it with `cargo run -p ownership-deep -- blocks/ownership-deep/code/data/used.txt`.

use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::env;
use std::fs;
use std::process::ExitCode;
use std::rc::Rc;

/// One line of the file. The day is not copied: it is a piece of the text of the file.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Entry<'t> {
    day: &'t str,
    units: u32,
}

/// All lines that are an entry.
fn entries(text: &str) -> Vec<Entry<'_>> {
    text.lines()
        .filter_map(|line| {
            let (day, units) = line.split_once(' ')?;
            let units = units.parse().ok()?;
            Some(Entry { day, units })
        })
        .collect()
}

/// The entry with more units, the first one if both have the same.
fn higher<'t>(left: Entry<'t>, right: Entry<'t>) -> Entry<'t> {
    if right.units > left.units {
        right
    } else {
        left
    }
}

/// `2026.02.01` becomes `2026-02-01`; what is right already stays as it is.
fn tidy(day: &str) -> Cow<'_, str> {
    if day.contains('.') {
        Cow::Owned(day.replace('.', "-"))
    } else {
        Cow::Borrowed(day)
    }
}

/// The price and the notice board belong to the whole house, so every flat owns them too.
struct Flat {
    name: String,
    units: u32,
    cents: Rc<Cell<u32>>,
    board: Rc<RefCell<Vec<String>>>,
}

impl Flat {
    fn cost(&self) -> u32 {
        self.units * self.cents.get()
    }

    /// `self` is only borrowed for reading, and still the board gets a new line.
    fn write_on_board(&self) {
        let line = format!("{}: {} cents", self.name, self.cost());
        self.board.borrow_mut().push(line);
    }
}

fn show_entries(text: &str) {
    let entries = entries(text);
    for entry in &entries {
        let day = tidy(entry.day);
        let how = match day {
            Cow::Borrowed(_) => "borrowed",
            Cow::Owned(_) => "a new text",
        };
        println!("{day}: {} units ({how})", entry.units);
    }
    if let Some(entry) = entries.into_iter().reduce(higher) {
        println!("most: {} units, up to {}", entry.units, tidy(entry.day));
    }
}

fn show_house(units: u32) {
    let cents = Rc::new(Cell::new(26));
    let board = Rc::new(RefCell::new(Vec::new()));
    let flat = |name: &str, units| Flat {
        name: name.to_string(),
        units,
        cents: Rc::clone(&cents),
        board: Rc::clone(&board),
    };
    let flats = [flat("flat 1", units), flat("flat 2", 100)];
    println!("owners of the price: {}", Rc::strong_count(&cents));

    flats.iter().for_each(Flat::write_on_board);
    cents.set(30);
    flats.iter().for_each(Flat::write_on_board);
    for line in board.borrow().iter() {
        println!("{line}");
    }
}

fn main() -> ExitCode {
    let Some(path) = env::args().nth(1) else {
        eprintln!("usage: <file>");
        return ExitCode::from(2);
    };
    match fs::read_to_string(&path) {
        Ok(text) => {
            show_entries(&text);
            show_house(entries(&text).iter().map(|entry| entry.units).sum());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: cannot read {path}: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use std::borrow::Cow;
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    use super::{Entry, Flat, entries, higher, tidy};

    #[test]
    fn an_entry_points_into_the_text() {
        let text = String::from("2026-01-18 62\nnonsense\n2026.02.01 68\n");
        let entries = entries(&text);
        assert_eq!(entries.len(), 2);
        // The same address: nothing was copied.
        assert_eq!(entries[0].day.as_ptr(), text.as_ptr());
    }

    #[test]
    fn the_higher_entry_outlives_the_list() {
        let text = String::from("a 1\nb 3\nc 3\n");
        let most = {
            let list = entries(&text);
            list.into_iter().reduce(higher)
        };
        assert_eq!(most, Some(Entry { day: "b", units: 3 }));
    }

    #[test]
    fn a_right_day_is_not_copied() {
        assert!(matches!(tidy("2026-02-01"), Cow::Borrowed("2026-02-01")));
        assert!(matches!(tidy("2026.02.01"), Cow::Owned(day) if day == "2026-02-01"));
    }

    #[test]
    fn a_new_price_reaches_every_flat() {
        let cents = Rc::new(Cell::new(26));
        let board = Rc::new(RefCell::new(Vec::new()));
        let flat = Flat {
            name: "flat 1".to_string(),
            units: 10,
            cents: Rc::clone(&cents),
            board: Rc::clone(&board),
        };
        assert_eq!(flat.cost(), 260);
        cents.set(30);
        flat.write_on_board();
        assert_eq!(*board.borrow(), ["flat 1: 300 cents"]);
    }
}
