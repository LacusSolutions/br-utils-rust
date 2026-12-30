//! Placeholder public API for the `cnpj-utils` crate.
//!
//! This crate keeps the initial `0.0.1` scaffold publishable while the real
//! API is designed.

/// Identifier of the `cnpj-utils` crate.
pub const CRATE_NAME: &str = env!("CARGO_PKG_NAME");

/// Returns a placeholder greeting identifying this crate.
#[must_use]
pub fn hello_world() -> &'static str {
    concat!("Hello from ", env!("CARGO_PKG_NAME"))
}
