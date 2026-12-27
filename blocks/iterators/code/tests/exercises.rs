//! Tests of the exercises. They are ignored until you solve them: `cargo test -p iterators -- --ignored`.

use iterators::{
    Countdown, Order, add_fee, by_customer, debtors, income, most_common, parse_amounts,
};

fn order(customer: &str, cents: u32, paid: bool) -> Order {
    Order {
        customer: customer.to_string(),
        cents,
        paid,
    }
}

fn orders() -> Vec<Order> {
    vec![
        order("Mia", 500, true),
        order("Leo", 120, false),
        order("Ann", 80, false),
        order("Mia", 70, true),
        order("Leo", 30, true),
    ]
}

#[test]
#[ignore = "exercise"]
fn exercise_1_debtors() {
    assert_eq!(debtors(&orders()), ["Leo", "Ann"]);
    assert_eq!(debtors(&[order("Mia", 1, true)]), Vec::<&str>::new());
}

#[test]
#[ignore = "exercise"]
fn exercise_2_income() {
    assert_eq!(income(&orders()), 600);
    assert_eq!(income(&[]), 0);
}

#[test]
#[ignore = "exercise"]
fn exercise_3_parse_amounts() {
    assert_eq!(parse_amounts("12, 5,7"), Ok(vec![12, 5, 7]));
    assert_eq!(parse_amounts(" 3 "), Ok(vec![3]));
    assert_eq!(parse_amounts("12, x5 ,7,y"), Err("x5".to_string()));
    assert_eq!(parse_amounts("1,-2"), Err("-2".to_string()));
}

#[test]
#[ignore = "exercise"]
fn exercise_4_add_fee() {
    let mut list = orders();
    add_fee(&mut list, 10);
    let cents: Vec<u32> = list.iter().map(|order| order.cents).collect();
    assert_eq!(cents, [500, 130, 90, 70, 30]);
}

#[test]
#[ignore = "exercise"]
fn exercise_5_by_customer() {
    let list = orders();
    let sums: Vec<(&str, u32)> = by_customer(&list).into_iter().collect();
    assert_eq!(sums, [("Ann", 80), ("Leo", 150), ("Mia", 570)]);
}

#[test]
#[ignore = "exercise"]
fn exercise_6_most_common() {
    assert_eq!(most_common(&["b", "a", "a", "b", "c"]), Some("b"));
    assert_eq!(most_common(&["c", "a", "b", "a"]), Some("a"));
    assert_eq!(most_common(&[7, 3, 3, 9, 9]), Some(3));
    assert_eq!(most_common::<u8>(&[]), None);
    // A `HashMap` has no order: choosing from it would give any of these thousand numbers.
    let twice: Vec<u32> = (0..1000).chain(0..1000).collect();
    assert_eq!(most_common(&twice), Some(0));
}

#[test]
#[ignore = "exercise"]
fn exercise_7_countdown() {
    let numbers: Vec<u32> = Countdown::new(3).take(10).collect();
    assert_eq!(numbers, [3, 2, 1]);

    // The methods of every iterator now work for yours as well.
    let sum: u32 = Countdown::new(4).filter(|number| number % 2 == 0).sum();
    assert_eq!(sum, 6);

    let mut short = Countdown::new(1);
    assert_eq!(short.next(), Some(1));
    assert_eq!(short.next(), None);
    assert_eq!(short.next(), None, "after the end it stays at the end");
}
