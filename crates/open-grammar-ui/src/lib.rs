//! Open-Grammar suggestion UI overlay.
//!
//! This crate is a planning-stage stub. No implementation yet.

use open_grammar_core::Result;

/// A grammar suggestion produced by the local model.
#[derive(Debug, Clone)]
pub struct Suggestion {
    pub original: String,
    pub replacement: String,
    pub start: usize,
    pub end: usize,
    pub reason: String,
}

/// UI overlay that renders suggestions over the captured text.
#[derive(Default, Debug, Clone)]
pub struct Overlay;

#[allow(clippy::new_without_default)]
impl Overlay {
    pub fn new() -> Self {
        Self
    }

    /// Render suggestions over a window (planning stub).
    pub fn render(&self, _suggestions: &[Suggestion]) -> Result<()> {
        Err(open_grammar_core::Error::NotImplemented(
            "UI overlay not yet implemented",
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ui_compiles() {
        assert!(true);
    }
}
