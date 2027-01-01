//! The program of the idioms-deep block: run it with `cargo run -p idioms-deep`.

use std::marker::PhantomData;
use std::mem;

use idioms_deep::utility::{Hall, Model, Utility};

/// Nobody has looked at the rows yet.
struct Raw;
/// No value is smaller than the one before it.
struct Checked;

/// Rows from another program. The state is a part of the type.
struct Import<State> {
    rows: Vec<(String, u32)>,
    state: PhantomData<State>,
}

impl Import<Raw> {
    fn new() -> Self {
        Self {
            rows: Vec::new(),
            state: PhantomData,
        }
    }

    fn row(mut self, day: impl Into<String>, value: u32) -> Self {
        self.rows.push((day.into(), value));
        self
    }

    /// The only way to a checked import. On an error the day of the bad row comes back.
    fn check(self) -> Result<Import<Checked>, String> {
        for pair in self.rows.windows(2) {
            if pair[1].1 < pair[0].1 {
                return Err(pair[1].0.clone());
            }
        }
        Ok(Import {
            rows: self.rows,
            state: PhantomData,
        })
    }
}

impl Import<Checked> {
    /// The units of each period. The subtraction cannot fail: the rows are checked.
    fn uses(&self) -> impl Iterator<Item = (&str, u32)> {
        self.rows
            .windows(2)
            .map(|pair| (pair[1].0.as_str(), pair[1].1 - pair[0].1))
    }
}

/// How the lines look.
#[derive(Debug, PartialEq)]
struct Style {
    title: String,
    width: usize,
    sign: String,
}

/// Collects the settings of a [`Style`]. What nobody sets gets a default.
#[derive(Default)]
#[must_use = "a builder does nothing before `build`"]
struct StyleBuilder {
    title: Option<String>,
    width: Option<usize>,
    sign: Option<String>,
}

impl StyleBuilder {
    fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    fn width(mut self, width: usize) -> Self {
        self.width = Some(width);
        self
    }

    fn sign(mut self, sign: impl Into<String>) -> Self {
        self.sign = Some(sign.into());
        self
    }

    /// `None` when a line would have no room.
    fn build(self) -> Option<Style> {
        let width = self.width.unwrap_or(8);
        if width == 0 {
            return None;
        }
        Some(Style {
            title: self.title.unwrap_or_else(|| "Import".to_string()),
            width,
            sign: self.sign.unwrap_or_else(|| "units".to_string()),
        })
    }
}

/// Collects lines and hands them out as full pages.
struct Pager {
    size: usize,
    lines: Vec<String>,
}

impl Pager {
    /// The page, if this line filled it.
    fn add(&mut self, line: String) -> Option<Vec<String>> {
        self.lines.push(line);
        (self.lines.len() >= self.size).then(|| mem::take(&mut self.lines))
    }

    /// All full pages of `lines`, and the last one even if it is not full.
    fn pages(mut self, lines: impl IntoIterator<Item = String>) -> Vec<Vec<String>> {
        let mut pages = Vec::new();
        for line in lines {
            pages.extend(self.add(line));
        }
        if !self.lines.is_empty() {
            pages.push(self.lines);
        }
        pages
    }
}

/// The library may add a kind of utility later, so this `match` needs `_`.
fn sign(utility: Utility) -> &'static str {
    match utility {
        Utility::Electricity => "kWh",
        Utility::Water | Utility::Gas => "m3",
        _ => "units",
    }
}

fn main() {
    let import = Import::new()
        .row("2026-05-01", 100)
        .row("2026-05-08", 112)
        .row("2026-05-15", 131)
        .row("2026-05-22", 139);
    let import = match import.check() {
        Ok(import) => import,
        Err(day) => {
            println!("the value of {day} is smaller than the one before");
            return;
        }
    };
    let builder = StyleBuilder::default()
        .title("Hall")
        .width(5)
        .sign(sign(Hall.utility()));
    let Some(style) = builder.build() else {
        println!("no room for the lines");
        return;
    };
    let width = style.width;
    let lines = import
        .uses()
        .map(|(day, units)| format!("{day}{units:>width$} {}", style.sign));
    let pager = Pager {
        size: 2,
        lines: Vec::new(),
    };
    for (index, page) in pager.pages(lines).iter().enumerate() {
        println!("{}, page {}", style.title, index + 1);
        println!("{}", page.join("\n"));
    }
}

#[cfg(test)]
mod tests {
    use super::{Import, Pager, StyleBuilder, Utility, sign};

    #[test]
    fn a_smaller_value_does_not_pass() {
        let bad = Import::new().row("a", 5).row("b", 4).row("c", 9).check();
        assert_eq!(bad.err(), Some("b".to_string()));
        let good = Import::new().row("a", 5).row("b", 5).row("c", 9).check();
        let uses = good.map(|import| import.uses().map(|(_, units)| units).collect::<Vec<_>>());
        assert_eq!(uses, Ok(vec![0, 4]));
    }

    #[test]
    fn the_builder_fills_the_gaps() {
        let style = StyleBuilder::default().width(3).build();
        let shown = style.map(|style| (style.title, style.width, style.sign));
        assert_eq!(shown, Some(("Import".to_string(), 3, "units".to_string())));
        assert_eq!(StyleBuilder::default().width(0).build(), None);
    }

    #[test]
    fn the_last_page_may_be_short() {
        let sizes = |count: u32| {
            let pager = Pager {
                size: 2,
                lines: Vec::new(),
            };
            let filled = pager.pages((0..count).map(|number| number.to_string()));
            filled.iter().map(Vec::len).collect::<Vec<_>>()
        };
        assert_eq!(sizes(0), Vec::<usize>::new());
        assert_eq!(sizes(4), [2, 2]);
        assert_eq!(sizes(5), [2, 2, 1]);
    }

    #[test]
    fn every_known_utility_has_a_sign() {
        assert_eq!(sign(Utility::Electricity), "kWh");
        assert_eq!(sign(Utility::Water), "m3");
        assert_eq!(sign(Utility::Gas), "m3");
    }
}
