# Contributing to Open-Grammar

Thank you for your interest in Open-Grammar! This is a **planning-stage** open-source project. We are designing the architecture before writing implementation code.

## How to contribute

### 1. Read the plan
Start with `docs/PLAN.md` for the architecture, tech stack, and open questions.

### 2. Open questions
We are actively deciding:
- GUI framework: `iced` vs `tauri`
- Local inference: `llama.cpp` vs `candle` vs `onnxruntime`
- First target OS: Linux, Windows, or macOS

Join the discussion in open issues labeled `architecture` or `RFC`.

### 3. Submitting changes
- Fork the repo and create a branch from `main`.
- Make your change.
- Add or update tests where applicable.
- Run `cargo test --workspace` and `cargo clippy --workspace`.
- Open a pull request with a clear description.

### 4. Code style
- Rust 2024 edition.
- Follow standard Rust formatting (`cargo fmt`).
- Clippy clean (`cargo clippy -- -D warnings`).

### 5. Conduct
Please read and follow our [Code of Conduct](CODE_OF_CONDUCT.md).

### 6. License
By contributing, you agree your contributions are licensed under the MIT License.

## Planning-stage note

No implementation has been written yet. Contributions at this stage are design documents, RFCs, issue triage, and proof-of-concept spikes. Implementation begins once the design is reviewed.
