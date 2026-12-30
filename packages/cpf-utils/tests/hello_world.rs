//! Tests for the placeholder greeting exposed by this crate.

use cpf_utils::{hello_world, CRATE_NAME};

#[test]
fn returns_crate_greeting() {
    assert_eq!("cpf-utils", CRATE_NAME);
    assert_eq!("Hello from cpf-utils", hello_world());
}
