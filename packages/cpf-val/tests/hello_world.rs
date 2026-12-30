//! Tests for the placeholder greeting exposed by this crate.

use cpf_val::{hello_world, CRATE_NAME};

#[test]
fn returns_crate_greeting() {
    assert_eq!("cpf-val", CRATE_NAME);
    assert_eq!("Hello from cpf-val", hello_world());
}
