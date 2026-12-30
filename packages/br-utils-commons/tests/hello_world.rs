//! Tests for the placeholder greeting exposed by this crate.

use br_utils_commons::{hello_world, CRATE_NAME};

#[test]
fn returns_crate_greeting() {
    assert_eq!("br-utils-commons", CRATE_NAME);
    assert_eq!("Hello from br-utils-commons", hello_world());
}
