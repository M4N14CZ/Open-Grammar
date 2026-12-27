# Open-Grammar — Project Plan

**Audience:** contributors, reviewers, and the [claude.com/open-source-max](https://claude.com/open-source-max) application.
**Status:** Planning only. No implementation yet.
**License:** MIT

---

## 1. Vision

Rebuild Grammarly as a free, open-source, **local-first** desktop application in Rust.

- Works **outside the browser** — scans any window/text field on the device (not just the web).
- **Local model only** — all grammar suggestions come from an on-device AI model; nothing is sent to a cloud server.
- **Zero cost, no account, no subscription.**
- Open source (MIT) so anyone can audit, extend, or self-host.

---

## 2. Scope (this planning phase)

| In scope | Out of scope (for now) |
|---|---|
| Architecture & tech stack decisions | Production shipping binaries |
| Local model scanning / detection | Browser extension (v1 focuses on desktop) |
| Cross-platform text capture strategy | Cloud sync / user accounts |
| Rust crate layout & dependency plan | Paid / premium features |
| Contribution & governance model | Mobile apps |

---

## 3. High-Level Architecture

```
+---------------------------------------------------------------+
|                     Open-Grammar Desktop                      |
|  +----------------+   +------------------+   +-------------+  |
|  |   UI Overlay   |<->|  Suggestion UI   |   |   Tray/     |  |
|  |  (per-window)  |   |  (underline +    |   |  Menu bar   |  |
|  |                |   |   replacement)   |   |   controller|  |
|  +----------------+   +------------------+   +------+------+  |
|           |                     ^                  |          |
|           v                     |                  v          |
|  +-----------------------------------------------------------+  |
|  |                     Core Daemon (Rust)                    |  |
|  |  +----------------+  +----------------+  +--------------+  |  |
|  |  |   Text Capture |  | Local Model    |  |  Config /    |  |  |
|  |  |   (per OS)     |  |  Scanner       |  |  Preferences |  |  |
|  |  +----------------+  +----------------+  +--------------+  |  |
|  |  +-----------------------------------------------------+  |  |
|  |  |              Grammar Suggestion Engine              |  |  |
|  |  |  (tokenize → local model inference → diff → apply)  |  |  |
|  |  +-----------------------------------------------------+  |  |
|  +-----------------------------------------------------------+  |
|           |                           |                       |
|  +--------v--------+          +--------v--------+             |
|  | OS accessibility |          | Local models on |             |
|  | APIs (win/mac/ln)|          | disk (GGUF etc) |             |
|  +----------------+          +-----------------+             |
+---------------------------------------------------------------+
                  |                      |
            Host OS              Model files (local)
```

### Components

1. **Text Capture layer** — OS-native accessibility APIs to read text under the cursor / focused field in any window:
   - Windows: UI Automation (`uiautomationcore`) / IAccessible
   - macOS: Accessibility API (`AXAPI`) + Application Services
   - Linux: AT-SPI2 / D-Bus
   - Fallback: OCR or clipboard polling for apps that don't expose text

2. **Local Model Scanner** — on startup, scans the device for runnable local models:
   - Detects installed runtimes: Ollama, llama.cpp, LM Studio, TensorRT-LLM, ONNX Runtime
   - Enumerates available GGUF / quantized models on disk
   - Probes VRAM/RAM and CPU to pick a model that fits
   - Reports "no suitable model found" with install instructions (e.g. `ollama pull`)

3. **Grammar Suggestion Engine** — sends the captured text to the local model with a grammar-correction prompt, parses the response, diffs against the original, and produces suggestion spans (underline / replace).

4. **UI Overlay** — non-blocking, per-window suggestion UI (red underline + hover replacement), inspired by Grammarly's browser extension but rendered natively per OS.

5. **Daemon / Tray** — background process with a system tray / menu bar for enable/disable, model selection, and per-app allow/block lists.

---

## 4. Proposed Rust Tech Stack

| Concern | Crate / Tool (candidates) |
|---|---|
| Language | Rust 2024 edition |
| Async runtime | `tokio` |
| GUI / overlay | `iced` (native, cross-platform) or `tauri` (webview) — to be decided |
| Accessibility / text capture | `windows-rs`, `core-foundation`/`core-graphics` (mac), `zbus`/`dbus` (Linux) |
| Local model inference | `llama.cpp` bindings (`llama.rs`), `candle`, or `onnxruntime` |
| Config / prefs | `serde` + `toml` or `confy` |
| CLI | `clap` |
| Logging | `tracing` |
| Error handling | `thiserror` / `anyhow` |
| Testing | `pytest`-style Rust: `cargo test`, `proptest` |

> **Decision pending:** The exact local-model inference crate and GUI framework will be chosen during the design review (see Open Questions).

---

## 5. Local Model Detection (key differentiator)

On first launch (and periodically), the app:

1. Checks environment variables (`OLLAMA_HOST`, `LMSTUDIO_HOST`, etc.)
2. Scans common model directories (`~/.ollama/models`, `~/Library/Application Support/lmstudio`, etc.)
3. Queries installed runtimes via their local APIs/CLIs
4. Probes system resources:
   - Total RAM
   - GPU VRAM (via `nvidia-smi`, `rocm-smi`, or integrated-GPU heuristics)
   - CPU cores / AVX2 / AVX-512 support
5. Selects the largest model that fits comfortably (quantized 4-bit GGUF preferred)
6. Falls back to a tiny model or suggests the user download one

All models stay **on-device**. No telemetry, no cloud calls.

---

## 6. Directory Layout (planned)

```
Open-Grammar/
├── Cargo.toml              # workspace root
├── LICENSE                 # MIT
├── README.md
├── CONTRIBUTING.md
├── CODE_OF_CONDUCT.md
├── .github/
│   ├── ISSUE_TEMPLATE/
│   └── workflows/
│       └── ci.yml
├── crates/
│   ├── open-grammar-core       # suggestion engine, config, events
│   ├── open-grammar-capture    # OS text capture (win/mac/ln)
│   ├── open-grammar-model      # local model scanner + inference client
│   ├── open-grammar-ui         # overlay + suggestion UI
│   └── open-grammar-daemon     # tray + main process
├── docs/
│   ├── ARCHITECTURE.md
│   ├── MODEL_DETECTION.md
│   └── PLATFORMS.md
├── prompts/
│   └── grammar_correction.txt  # system prompt sent to local model
└── targets/                  # per-platform build notes
```

---

## 7. Open Questions (for contributors)

- GUI framework: `iced` (pure Rust, native) vs `tauri` (webview, easier rich text)?
- Local inference: `llama.cpp` bindings vs `candle` vs `onnxruntime`?
- Which OS to target first for the MVP (Linux, Windows, or macOS)?
- How to handle secure-text fields (passwords) — exclude by default?
- Default model to recommend (small, permissive license, good at grammar)?

---

## 8. Contribution

This is a planning-stage repo. Issues, RFCs, and architecture feedback are welcome. Implementation begins after the design is reviewed.

See `CONTRIBUTING.md` (to be written).

---

## 9. License

MIT License. See `LICENSE`.
