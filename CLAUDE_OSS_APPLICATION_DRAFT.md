# Claude for Open Source — Application Draft (Open-Grammar)

**Official form:** https://claude.com/contact-sales/claude-for-oss  
**Submission method:** GitHub OAuth (you must submit this yourself — I cannot log in as you)  
**Max words for explanation:** 500

---

## Form fields to fill

| Field | Value to enter |
|---|---|
| First name | [Your First Name] |
| Last name | [Your Last Name] |
| Email address | [Your Email — use the one tied to your Claude account] |
| GitHub username | M4N14CZ |
| GitHub repository URL | https://github.com/M4N14CZ/Open-Grammar |
| Eligibility route | Ecosystem Impact Track (discretionary) |
| Why you qualify (≤500 words) | See below |
| How you plan to use Claude Ultra | See below |

---

## Draft: "Why you qualify" (Ecosystem Impact Track, ~330 words)

I am applying under the Ecosystem Impact Track. I am the creator and sole maintainer of Open-Grammar (github.com/M4N14CZ/Open-Grammar), a free, open-source, local-first Grammarly alternative written in Rust.

**The project.** Open-Grammar is a desktop application that provides grammar and writing suggestions outside the browser — in any window or text field on the user's device. Unlike Grammarly's browser extension and cloud-based model, Open-Grammar runs entirely on-device: a local AI model generates all suggestions, nothing is sent to a server, there is no account, no subscription, and no telemetry. It is MIT licensed.

**Why it matters.** Grammar-checking tools are widely used by students, professionals, and non-native English speakers, but existing options either lock features behind subscriptions or require sending private text to third-party cloud models. A genuinely free, local, open-source alternative addresses privacy, cost, and accessibility gaps in the ecosystem. Open-Grammar is designed to work across Windows, macOS, and Linux, using OS accessibility APIs to read text under the cursor and a local model scanner (Ollama, llama.cpp, LM Studio, ONNX Runtime, TensorRT-LLM) to select a model that fits the device's RAM/VRAM.

**My role.** I single-handedly conceived the architecture, selected the Rust toolchain (tokio, tracing, clap, serde, thiserror), designed a five-crate workspace (core, capture, model, ui, daemon), wrote the MIT license, and established contributing/governance docs. The repository is public and actively maintained.

**Current state.** This is a planning-stage repository. The codebase contains crate stubs and a detailed design document (docs/PLAN.md); implementation has not yet begun. I do not yet meet the published numerical thresholds (dependent repos, downloads, merged PRs, external contributors, OpenSSF score) because the project is new. I am applying under the Ecosystem Impact Track because the project addresses a clear ecosystem need — free, private, local grammar assistance — and I am asking for Claude Ultra to support the implementation phase.

**Planned Claude Ultra usage.** If approved, I will use Claude Code and Claude Ultra to: implement the local model scanner and per-OS text capture layer; build the grammar suggestion engine (prompting, inference, diffing); develop the non-blocking UI overlay (red underline + replacement); write tests and CI; and review contributions. I will review and test all generated changes before merging.

---

## Draft: "How you plan to use Claude Ultra"

I plan to use Claude Ultra and Claude Code to implement Open-Grammar: the local model scanner, per-OS text capture (Windows UI Automation, macOS AXAPI, Linux AT-SPI2), the grammar suggestion engine, and the native UI overlay. I will use it for code review, debugging, test writing, and documentation, reviewing and testing all generated changes before merging.

---

## Eligibility checklist (confirm before submitting)

- [ ] I am an individual (natural person), not a company/organization
- [ ] I am at least 18 years old
- [ ] I reside in a region where Claude.ai is available
- [ ] My GitHub account (M4N14CZ) is at least 2 years old
- [ ] I have public open-source activity within the last 90 days
- [ ] Open-Grammar is under an OSI-approved license (MIT ✅)
- [ ] I am not an Anthropic employee, contractor, agent, or immediate family/household member
- [ ] My explanation is within 500 words
- [ ] Repository URL is public and the LICENSE is visible

---

## Honest assessment

Open-Grammar is a new, planning-stage repo with no users, contributors, or downloads yet. It does **not** meet the published numerical thresholds (500+ dependent repos, 200k+ monthly downloads, 100+ merged PRs in repos you don't own, 20+ unique external contributors, or OpenSSF criticality 0.4+). Approval is not guaranteed — the Ecosystem Impact Track is discretionary, and Anthropic may reject the application.

**To strengthen your chances:** build the project, earn stars/forks/contributors, publish crates on crates.io, and accumulate public activity before applying. Meeting the published thresholds would put you on the Maintainer Track instead of the discretionary Ecosystem Impact Track.

**Do not** fabricate metrics, stars, downloads, or contributions — Anthropic can reject or revoke subscriptions for false information, and duplicate applications may be disregarded.
