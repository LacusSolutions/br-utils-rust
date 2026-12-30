//! Tests for the placeholder greeting exposed by this crate.

use cnpj_utils::{hello_world, CRATE_NAME};

#[test]
fn returns_crate_greeting() {
    assert_eq!("cnpj-utils", CRATE_NAME);
    assert_eq!("Hello from cnpj-utils", hello_world());
}
