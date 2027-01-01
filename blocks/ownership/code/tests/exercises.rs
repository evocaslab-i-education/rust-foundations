//! Tests of the exercises. They are ignored until you solve them: `cargo test -p ownership -- --ignored`.

use ownership::{add_song, append_total, longest_title, take_next, trim_zeros};

fn songs(titles: &[&str]) -> Vec<String> {
    titles.iter().map(ToString::to_string).collect()
}

#[test]
#[ignore = "exercise"]
fn exercise_1_append_total() {
    assert_eq!(append_total(vec![1, 2, 3]), [1, 2, 3, 6]);
    assert_eq!(append_total(Vec::new()), [0]);

    // There is room for more, so the list that comes back can stay at the same place in memory.
    let mut values = Vec::with_capacity(8);
    values.extend([4, 5]);
    let place = values.as_ptr();
    let result = append_total(values);
    assert_eq!(result, [4, 5, 9]);
    assert_eq!(result.as_ptr(), place, "the list was copied");
}

#[test]
#[ignore = "exercise"]
fn exercise_2_trim_zeros() {
    assert_eq!(trim_zeros(&[0, 0, 1, 0, 2, 0]), [1, 0, 2]);
    assert_eq!(trim_zeros(&[5]), [5]);
    assert_eq!(trim_zeros(&[0, 0]), []);
    assert_eq!(trim_zeros(&[]), []);
}

#[test]
#[ignore = "exercise"]
fn exercise_3_add_song() {
    let mut playlist = songs(&["Dawn"]);
    assert!(add_song(&mut playlist, "Rain"));
    assert!(!add_song(&mut playlist, "Dawn"));
    assert!(add_song(&mut playlist, "rain"));
    assert_eq!(playlist, ["Dawn", "Rain", "rain"]);
}

#[test]
#[ignore = "exercise"]
fn exercise_4_take_next() {
    let mut queue = songs(&["one", "two", "three"]);
    let text = queue[0].as_ptr();
    let taken = take_next(&mut queue);
    assert_eq!(taken.as_deref(), Some("one"));
    assert_eq!(
        taken.map(|title| title.as_ptr()),
        Some(text),
        "the text was copied"
    );
    assert_eq!(queue, ["two", "three"]);
    assert_eq!(take_next(&mut Vec::new()), None);
}

#[test]
#[ignore = "exercise"]
fn exercise_5_longest_title() {
    // "мир" has 3 characters and 6 bytes.
    assert_eq!(longest_title(&songs(&["мир", "four"])), Some("four"));
    assert_eq!(longest_title(&songs(&["ab", "cd", "e"])), Some("ab"));
    assert_eq!(longest_title(&songs(&[])), None);
}
