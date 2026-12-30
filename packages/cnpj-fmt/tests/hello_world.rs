//! Tests for the placeholder greeting exposed by this crate.

use cnpj_fmt::{hello_world, CRATE_NAME};

#[test]
fn returns_crate_greeting() {
    assert_eq!("cnpj-fmt", CRATE_NAME);
    assert_eq!("Hello from cnpj-fmt", hello_world());
}
