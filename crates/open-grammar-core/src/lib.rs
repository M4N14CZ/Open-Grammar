//! Open-Grammar core: suggestion engine, config, and event types.
//!
//! This crate is a planning-stage stub. No implementation yet.

/// Result type used across the Open-Grammar crates.
pub type Result<T> = std::result::Result<T, Error>;

/// Open-Grammar core error type.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("not yet implemented: {0}")]
    NotImplemented(&'static str),
    #[error("{0}")]
    Other(#[from] anyhow::Error),
}

#[cfg(test)]
mod tests {
    #[test]
    fn core_compiles() {
        assert!(true);
    }
}
