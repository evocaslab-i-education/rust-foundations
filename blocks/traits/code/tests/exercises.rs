//! Tests of the exercises. They are ignored until you solve them: `cargo test -p traits -- --ignored`.

use traits::{
    Figure, Money, Rectangle, RightTriangle, Task, Vector, largest, most_common, total_area,
};

fn task(priority: u8, title: &str) -> Task {
    Task {
        priority,
        title: title.to_owned(),
    }
}

#[test]
#[ignore = "exercise"]
fn exercise_1_largest() {
    assert_eq!(largest(&[3, 9, 2]), Some(9));
    assert_eq!(largest(&['a', 'z', 'b']), Some('z'));
    assert_eq!(largest(&[1.5, -2.0]), Some(1.5));
    assert_eq!(largest::<u8>(&[]), None);
}

#[test]
#[ignore = "exercise"]
fn exercise_2_total_area() {
    let figures: Vec<Box<dyn Figure>> = vec![
        Box::new(Rectangle {
            width: 2.0,
            height: 3.0,
        }),
        Box::new(RightTriangle {
            base: 4.0,
            height: 1.0,
        }),
    ];
    assert!((total_area(&figures) - 8.0).abs() < 1e-9);
    assert!(total_area(&[]).abs() < 1e-9);
}

#[test]
#[ignore = "exercise"]
fn exercise_3_vector_add() {
    let sum = Vector { x: 1, y: 2 } + Vector { x: 3, y: -5 };
    assert_eq!(sum, Vector { x: 4, y: -3 });
}

#[test]
#[ignore = "exercise"]
fn exercise_4_money() {
    assert_eq!(Money(1205).to_string(), "12.05 UAH");
    assert_eq!(Money(7).to_string(), "0.07 UAH");
    assert_eq!(Money(300).to_string(), "3.00 UAH");
}

#[test]
#[ignore = "exercise"]
fn exercise_5_task_order() {
    let mut tasks = vec![task(1, "sleep"), task(5, "test"), task(5, "build")];
    tasks.sort();
    assert_eq!(tasks, [task(5, "build"), task(5, "test"), task(1, "sleep")]);
}

#[test]
#[ignore = "exercise"]
fn exercise_6_most_common() {
    assert_eq!(most_common(&["a", "b", "b"]), Some("b"));
    assert_eq!(most_common(&[2, 1, 1, 2]), Some(2));
    assert_eq!(most_common(&[7]), Some(7));
    assert_eq!(most_common::<i32>(&[]), None);
}
