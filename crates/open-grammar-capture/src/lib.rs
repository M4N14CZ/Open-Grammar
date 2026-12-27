//! Open-Grammar OS text capture layer (Windows/macOS/Linux accessibility).
//!
//! This crate is a planning-stage stub. No implementation yet.

use open_grammar_core::Result;

/// Captured text from a focused window/field.
#[derive(Debug, Clone)]
pub struct CapturedText {
    pub text: String,
    pub window_id: String,
    pub app_name: String,
}

/// Text capture trait, implemented per OS.
pub trait TextCapture {
    fn capture_focused(&self) -> Result<CapturedText>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capture_compiles() {
        assert!(true);
    }
}
