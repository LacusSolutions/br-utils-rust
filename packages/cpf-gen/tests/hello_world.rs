//! Tests for the placeholder greeting exposed by this crate.

use cpf_gen::{hello_world, CRATE_NAME};

#[test]
fn returns_crate_greeting() {
    assert_eq!("cpf-gen", CRATE_NAME);
    assert_eq!("Hello from cpf-gen", hello_world());
}
