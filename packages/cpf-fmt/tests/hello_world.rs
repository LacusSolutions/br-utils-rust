//! Tests for the placeholder greeting exposed by this crate.

use cpf_fmt::{hello_world, CRATE_NAME};

#[test]
fn returns_crate_greeting() {
    assert_eq!("cpf-fmt", CRATE_NAME);
    assert_eq!("Hello from cpf-fmt", hello_world());
}
