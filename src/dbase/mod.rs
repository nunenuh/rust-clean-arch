//! Connections and DB models, one folder per database (specs/data/dbase.md).
//! Only repositories and startup import this.

pub mod psql;

/// Unit tests
#[cfg(test)]
pub(crate) mod tests;
