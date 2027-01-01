//! Tests of the exercises. They are ignored until you solve them: `cargo test -p traits -- --ignored`.

use traits::{Bike, Carrier, Parcel, cheapest, largest};

/// A carrier made for the tests: the price depends on the width, and wide parcels are refused.
struct Van {
    name: &'static str,
    base: u32,
    max_width: u32,
}

impl Carrier for Van {
    fn name(&self) -> String {
        self.name.to_string()
    }

    fn price(&self, parcel: &Parcel) -> Option<u32> {
        if parcel.width > self.max_width {
            return None;
        }
        Some(self.base + parcel.width)
    }
}

fn van(name: &'static str, base: u32, max_width: u32) -> Box<dyn Carrier> {
    Box::new(Van {
        name,
        base,
        max_width,
    })
}

fn parcel(width: u32, grams: u32) -> Parcel {
    Parcel {
        width,
        height: 20,
        depth: 10,
        grams,
    }
}

#[test]
#[ignore = "exercise"]
fn exercise_1_cube() {
    let expected = Parcel {
        width: 15,
        height: 15,
        depth: 15,
        grams: 700,
    };
    assert_eq!(Parcel::cube(15, 700), expected);
}

#[test]
#[ignore = "exercise"]
fn exercise_2_wrap() {
    let mut present = parcel(30, 1000);
    present.wrap(2, 150);
    let expected = Parcel {
        width: 34,
        height: 24,
        depth: 14,
        grams: 1150,
    };
    assert_eq!(present, expected, "paper lies on both faces of each side");
}

#[test]
#[ignore = "exercise"]
fn exercise_3_display() {
    assert_eq!(parcel(30, 1250).to_string(), "30x20x10 cm, 1.250 kg");
    assert_eq!(parcel(5, 7).to_string(), "5x20x10 cm, 0.007 kg");
    assert_eq!(parcel(5, 2000).to_string(), "5x20x10 cm, 2.000 kg");
}

#[test]
#[ignore = "exercise"]
fn exercise_4_offer() {
    let small = Van {
        name: "small van",
        base: 300,
        max_width: 40,
    };
    assert_eq!(small.offer(&parcel(30, 1)), "small van: 330 cents");
    assert_eq!(small.offer(&parcel(41, 1)), "small van: does not take it");
}

#[test]
#[ignore = "exercise"]
fn exercise_5_bike_price() {
    let bike = Bike {
        max_grams: 3000,
        per_kilogram: 250,
    };
    assert_eq!(bike.price(&parcel(10, 1)), Some(250));
    assert_eq!(bike.price(&parcel(10, 1000)), Some(250));
    assert_eq!(bike.price(&parcel(10, 1001)), Some(500));
    assert_eq!(bike.price(&parcel(10, 3000)), Some(750));
    assert_eq!(bike.price(&parcel(10, 3001)), None);
}

#[test]
#[ignore = "exercise"]
fn exercise_6_cheapest() {
    let carriers = [
        van("narrow", 100, 20),
        van("first", 300, 100),
        van("second", 300, 100),
        van("dear", 900, 200),
    ];
    let choose = |width| cheapest(&carriers, &parcel(width, 1));
    assert_eq!(choose(20).as_deref(), Some("narrow"));
    assert_eq!(choose(21).as_deref(), Some("first"));
    assert_eq!(choose(150).as_deref(), Some("dear"));
    assert_eq!(choose(201), None);
    assert_eq!(cheapest(&[], &parcel(1, 1)), None);
}

#[test]
#[ignore = "exercise"]
fn exercise_7_largest() {
    assert_eq!(largest(&[3, 9, 2]), Some(9));
    assert_eq!(largest(&['a', 'z', 'b']), Some('z'));
    assert_eq!(largest(&[-1.5, -2.0]), Some(-1.5));
    assert_eq!(largest::<u8>(&[]), None);
}
