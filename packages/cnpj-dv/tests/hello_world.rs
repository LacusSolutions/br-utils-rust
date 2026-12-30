//! Tests for the placeholder greeting exposed by this crate.

use cnpj_dv::{hello_world, CRATE_NAME};

#[test]
fn returns_crate_greeting() {
    assert_eq!("cnpj-dv", CRATE_NAME);
    assert_eq!("Hello from cnpj-dv", hello_world());
}
