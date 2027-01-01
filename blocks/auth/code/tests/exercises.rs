//! Tests of the exercises. They are ignored until you solve them: `cargo test -p auth -- --ignored`.

use auth::{Attempts, MAX_WRONG, PAUSE, Parcel, PickupCode, Refusal, User};
use auth::{code_digest, key_in_header, open_locker, see};

fn parcels() -> Vec<Parcel> {
    [(7, "ada", 21), (8, "alan", 22)]
        .map(|(number, owner, locker)| Parcel {
            number,
            owner: owner.to_string(),
            locker,
        })
        .into()
}

fn customer(name: &str) -> User {
    User::Customer(name.to_string())
}

#[test]
#[ignore = "exercise"]
fn exercise_1_debug() {
    let code = PickupCode("q7x2m9kd4wzr8t5hc3vb".to_string());
    assert_eq!(format!("{code:?}"), "PickupCode(hidden)");
    assert_eq!(format!("{:?}", Some(&code)), "Some(PickupCode(hidden))");
}

#[test]
#[ignore = "exercise"]
fn exercise_2_key_in_header() {
    assert_eq!(key_in_header("Locker-Key abc"), Some("abc"));
    assert_eq!(key_in_header("locker-key ABC"), Some("ABC"));
    for bad in [
        "",
        "abc",
        "Locker-Key",
        "Locker-Key ",
        "Locker-Key a b",
        "Bearer abc",
        "Locker-Keyabc",
    ] {
        assert_eq!(key_in_header(bad), None, "`{bad}`");
    }
}

#[test]
#[ignore = "exercise"]
fn exercise_3_code_digest() {
    // The example `abc` of the standard, FIPS 180-4.
    assert_eq!(
        code_digest(&PickupCode("abc".to_string())),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_ne!(
        code_digest(&PickupCode("q7x2m9kd4wzr8t5hc3vb".to_string())),
        code_digest(&PickupCode("q7x2m9kd4wzr8t5hc3vc".to_string()))
    );
}

#[test]
#[ignore = "exercise"]
fn exercise_4_see() {
    let parcels = parcels();
    assert_eq!(see(Some(&customer("ada")), &parcels, 7), Ok(&parcels[0]));
    assert_eq!(see(Some(&User::Support), &parcels, 8), Ok(&parcels[1]));
    let others = see(Some(&customer("ada")), &parcels, 8);
    let missing = see(Some(&customer("ada")), &parcels, 9);
    assert_eq!(others, Err(Refusal::NotFound));
    assert_eq!(others, missing);
    assert_eq!(see(None, &parcels, 7), Err(Refusal::WhoAreYou));
    assert_eq!(see(None, &parcels, 9), Err(Refusal::WhoAreYou));
}

#[test]
#[ignore = "exercise"]
fn exercise_5_open_locker() {
    let parcels = parcels();
    assert_eq!(open_locker(Some(&customer("alan")), &parcels, 8), Ok(22));
    assert_eq!(
        open_locker(Some(&customer("alan")), &parcels, 7),
        Err(Refusal::NotFound)
    );
    assert_eq!(
        open_locker(Some(&User::Support), &parcels, 7),
        Err(Refusal::NotAllowed)
    );
    assert_eq!(
        open_locker(Some(&User::Support), &parcels, 9),
        Err(Refusal::NotFound)
    );
    assert_eq!(open_locker(None, &parcels, 7), Err(Refusal::WhoAreYou));
}

#[test]
#[ignore = "exercise"]
fn exercise_6_may_try() {
    let mut attempts = Attempts::default();
    assert!(attempts.may_try(21, 1000));
    attempts.wrong.insert(21, (MAX_WRONG - 1, 1000));
    assert!(attempts.may_try(21, 1000));
    attempts.wrong.insert(21, (MAX_WRONG, 1000));
    assert!(!attempts.may_try(21, 1000));
    assert!(!attempts.may_try(21, 1000 + PAUSE - 1));
    assert!(attempts.may_try(21, 1000 + PAUSE));
    assert!(attempts.may_try(22, 1000), "another locker is not blocked");
}

#[test]
#[ignore = "exercise"]
fn exercise_7_note() {
    let mut attempts = Attempts::default();
    attempts.note(21, 1000, false);
    attempts.note(21, 1005, false);
    assert_eq!(attempts.wrong.get(&21), Some(&(2, 1005)));
    assert_eq!(attempts.wrong.get(&22), None);
    attempts.note(21, 1010, true);
    attempts.note(21, 1020, false);
    assert_eq!(attempts.wrong.get(&21), Some(&(1, 1020)));

    let mut attempts = Attempts::default();
    for second in 0..u64::from(MAX_WRONG) {
        attempts.note(21, second, false);
    }
    let last = u64::from(MAX_WRONG) - 1;
    assert_eq!(attempts.wrong.get(&21), Some(&(MAX_WRONG, last)));
    // The pause is over: the count begins anew.
    attempts.note(21, last + PAUSE, false);
    assert_eq!(attempts.wrong.get(&21), Some(&(1, last + PAUSE)));
}
