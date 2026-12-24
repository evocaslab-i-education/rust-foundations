//! Tests of the exercises. They are ignored until you solve them: `cargo test -p basics -- --ignored`.

use basics::{Light, first_word, fizz_buzz, min_max, next_light, sentence, sum_of_even};

#[test]
#[ignore = "exercise"]
fn exercise_1_sum_of_even() {
    assert_eq!(sum_of_even(&[1, 2, 3, 4]), 6);
    assert_eq!(sum_of_even(&[-2, -1]), -2);
    assert_eq!(sum_of_even(&[]), 0);
}

#[test]
#[ignore = "exercise"]
fn exercise_2_fizz_buzz() {
    assert_eq!(fizz_buzz(3), "Fizz");
    assert_eq!(fizz_buzz(10), "Buzz");
    assert_eq!(fizz_buzz(30), "FizzBuzz");
    assert_eq!(fizz_buzz(7), "7");
}

#[test]
#[ignore = "exercise"]
fn exercise_3_first_word() {
    assert_eq!(first_word("  hello world"), "hello");
    assert_eq!(first_word("Привіт, світе"), "Привіт,");
    assert_eq!(first_word("   "), "");
}

#[test]
#[ignore = "exercise"]
fn exercise_4_min_max() {
    assert_eq!(min_max(&[3, -1, 8]), Some((-1, 8)));
    assert_eq!(min_max(&[5]), Some((5, 5)));
    assert_eq!(min_max(&[]), None);
}

#[test]
#[ignore = "exercise"]
fn exercise_5_next_light() {
    assert_eq!(next_light(Light::Red), Light::Green);
    assert_eq!(next_light(Light::Green), Light::Yellow);
    assert_eq!(next_light(Light::Yellow), Light::Red);
}

#[test]
#[ignore = "exercise"]
fn exercise_6_sentence() {
    let words = vec![
        String::from("Rust"),
        String::from("is"),
        String::from("fun"),
    ];
    assert_eq!(sentence(&words), "Rust is fun");
    assert_eq!(sentence(&[]), "");
}
