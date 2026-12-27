//! Open-Grammar local model scanner and inference client.
//!
//! This crate is a planning-stage stub. No implementation yet.

use open_grammar_core::Result;

/// A locally-discovered model that can run on this device.
#[derive(Debug, Clone)]
pub struct LocalModel {
    pub name: String,
    pub path: std::path::PathBuf,
    pub size_bytes: u64,
    pub runtime: ModelRuntime,
}

/// Detected local inference runtime.
#[derive(Debug, Clone, PartialEq)]
pub enum ModelRuntime {
    Ollama,
    LlamaCpp,
    LMStudio,
    OnnxRuntime,
    TensorRtLLM,
    Unknown,
}

/// Scans the device for runnable local models.
#[derive(Default, Debug)]
pub struct ModelScanner;

#[allow(clippy::new_without_default)]
impl ModelScanner {
    pub fn new() -> Self {
        Self
    }

    /// Scan for available local models.
    pub fn scan(&self) -> Result<Vec<LocalModel>> {
        Err(open_grammar_core::Error::NotImplemented(
            "model scanning not yet implemented",
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_compiles() {
        assert!(true);
    }
}
