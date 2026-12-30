//! Tests for the placeholder greeting exposed by this crate.

use cnpj_gen::{hello_world, CRATE_NAME};

#[test]
fn returns_crate_greeting() {
    assert_eq!("cnpj-gen", CRATE_NAME);
    assert_eq!("Hello from cnpj-gen", hello_world());
}
