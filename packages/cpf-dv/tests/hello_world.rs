//! Tests for the placeholder greeting exposed by this crate.

use cpf_dv::{hello_world, CRATE_NAME};

#[test]
fn returns_crate_greeting() {
    assert_eq!("cpf-dv", CRATE_NAME);
    assert_eq!("Hello from cpf-dv", hello_world());
}
