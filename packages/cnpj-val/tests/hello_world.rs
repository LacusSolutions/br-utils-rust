//! Tests for the placeholder greeting exposed by this crate.

use cnpj_val::{hello_world, CRATE_NAME};

#[test]
fn returns_crate_greeting() {
    assert_eq!("cnpj-val", CRATE_NAME);
    assert_eq!("Hello from cnpj-val", hello_world());
}
