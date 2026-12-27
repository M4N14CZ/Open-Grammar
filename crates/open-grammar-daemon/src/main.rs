//! Open-Grammar daemon entry point.
//!
//! This crate is a planning-stage stub. No implementation yet.

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Planned startup sequence:
    // 1. Load config / preferences
    // 2. Scan for local models
    // 3. Start text capture per OS
    // 4. Start UI overlay
    // 5. Show tray / menu bar controller

    eprintln!("Open-Grammar daemon starting (planning stage)");
    eprintln!("Open-Grammar daemon ready");
    Ok(())
}
