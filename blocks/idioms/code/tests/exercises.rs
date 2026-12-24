//! Tests of the exercises. They are ignored until you solve them: `cargo test -p idioms -- --ignored`.

use idioms::{Buffer, Email, Job, Post, Request, RequestBuilder, shout_all};

fn steps(names: &[&str]) -> Vec<String> {
    names.iter().map(|&name| name.to_owned()).collect()
}

#[test]
#[ignore = "exercise"]
fn exercise_1_email() {
    assert_eq!(
        Email::parse("ann@example.org").map(|email| email.as_str().to_owned()),
        Some(String::from("ann@example.org"))
    );
    for bad in ["", "ann", "@example.org", "ann@", "a@b@c", "a b@c", "a@c "] {
        assert_eq!(Email::parse(bad), None, "{bad:?} must be rejected");
    }
}

#[test]
#[ignore = "exercise"]
fn exercise_2_add_line() {
    let draft = Post::new().add_line("one").add_line(String::from("two"));
    assert!(format!("{draft:?}").contains(r#"["one", "two"]"#));
}

#[test]
#[ignore = "exercise"]
fn exercise_3_publish() {
    let post = Post::new().add_line("one").add_line("two").publish();
    assert_eq!(post.text(), "one\ntwo");
}

#[test]
#[ignore = "exercise"]
fn exercise_4_build() {
    let request = RequestBuilder::new("https://example.org")
        .header("Accept", "text/plain")
        .build();
    assert_eq!(
        request,
        Some(Request {
            url: String::from("https://example.org"),
            headers: vec![(String::from("Accept"), String::from("text/plain"))],
            retries: 3,
        })
    );
    let once = RequestBuilder::new("u").retries(0).build();
    assert_eq!(once.map(|request| request.retries), Some(0));
    assert_eq!(RequestBuilder::new("").build(), None);
}

#[test]
#[ignore = "exercise"]
fn exercise_5_flush() {
    let mut buffer = Buffer::default();
    assert_eq!(buffer.flush(), Vec::<String>::new());
    assert_eq!(buffer.flushes, 0);
    buffer.lines = steps(&["a", "b"]);
    assert_eq!(buffer.flush(), ["a", "b"]);
    assert_eq!(buffer.lines, Vec::<String>::new());
    assert_eq!(buffer.flushes, 1);
}

#[test]
#[ignore = "exercise"]
fn exercise_6_advance() {
    let mut job = Job::Queued(steps(&["a", "b"]));
    job.advance();
    assert_eq!(
        job,
        Job::Running {
            current: String::from("a"),
            rest: steps(&["b"]),
        }
    );
    job.advance();
    assert_eq!(
        job,
        Job::Running {
            current: String::from("b"),
            rest: Vec::new(),
        }
    );
    job.advance();
    assert_eq!(job, Job::Done);
    job.advance();
    assert_eq!(job, Job::Done);

    let mut empty = Job::Queued(Vec::new());
    empty.advance();
    assert_eq!(empty, Job::Done);
}

#[test]
#[ignore = "exercise"]
fn exercise_7_shout_all() {
    assert_eq!(shout_all(["go", "Київ"]), ["GO!", "КИЇВ!"]);
    assert_eq!(shout_all(vec![String::from("x")]), ["X!"]);
    assert_eq!(shout_all(Vec::<&str>::new()), Vec::<String>::new());
}
