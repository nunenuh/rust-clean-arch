//! Used by 2+ modules, owned by none. Same layout as a module, without usecases or inputs.

pub mod deps;
pub mod domain;
pub mod repositories;
pub mod services;

pub use deps::Deps;

/// Unit tests
#[cfg(test)]
pub(crate) mod tests;
