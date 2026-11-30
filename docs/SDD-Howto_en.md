# Developer Guide: SpecDD & GitHub Spec Kit (`photo_desc`)

Welcome to the `photo_desc` project! We use a combination of **SpecDD** (Architectural source of truth) and **GitHub Spec Kit** (Feature development) to keep the Rust workspace robust across native CLI and WebAssembly (Spin/Wasmtime) targets while rapidly building new capabilities.
This guide explains how you, as a developer or AI agent, should work with them on a daily basis.

## Why Two Frameworks?

- **SpecDD (`.sdd` files / Constitution & ADRs):** This is the project's "constitution". It defines architectural crate boundaries (`photo_desc_core`, `photo_desc_cli`, `photo_desc_spin`), strict target constraints (e.g., no host OS dependencies in WASM-compatible `core`), and JSON schema guarantees. It rarely changes.
- **GitHub Spec Kit (Flow-Forward Spec):** This is the structured "work order". When building something new, we use an iterative, agent-driven process (Plan -> Tasks -> Implement -> Converge) to safely guide the feature through all affected crates.

## The Flow-Forward Workflow (Agentic SDD)

Since our project is organized as a modular Rust Cargo workspace supporting both native execution (with hardware detection) and sandboxed Spin/Wasmtime components, we orchestrate feature development from the workspace root to prevent architectural drift.

### 1. Check Constraints (Read SpecDD)

Before starting, inspect the SpecDD status (`sdd_context`, `sdd_check_intent`, `sdd_next`) and `.sdd` files. They tell you what you **must** do and what is **forbidden** (e.g., importing `sysinfo` inside `photo_desc_core`).

### 2. Specify & Plan (Design Phase)

Before any code or specs are written, create a **feature branch** (e.g., `feature/issue-1-hardware-detection`) in the repository.

**Spec Location:**
- **Cross-crate features** are created in the root workspace under `specs/features/<feature-name>/` (or managed via `sdd_new`).
- **Crate-local features** that only affect a single crate can be scoped specifically to that crate in the plan and tasks.

- **`Run /speckit.specify` (or `sdd_new`):** Define the initial requirements and acceptance criteria for the feature.
- **`Run /speckit.plan`:** Analyze the requirements against the SpecDD constitution and ADRs, formulating an architectural plan that defines how `photo_desc_core`, `photo_desc_cli`, and `photo_desc_spin` interact.

### 3. Work Breakdown (Tasks)

- **`Run /speckit.tasks`:** Translate the architectural plan into specific subtasks.
  - **Crucial for the Cargo workspace:** Tasks must explicitly state which crate is modified (e.g., "Define `PhotoAnalysis` struct and traits in `crates/photo_desc_core`", then "Implement `sysinfo` hardware detector in `crates/photo_desc_cli`").
  - The order is binding: shared traits and data structures in `photo_desc_core` come first.

### 4. Implementation & Converge (The Iterative Loop)

This step replaces the traditional, error-prone "Big Bang" pull request.

- **`Run /speckit.implement`:** Work on the next pending task, modify the code in the corresponding crate, add unit/integration tests (including SpecDD test reference comments where required), and verify compilation (`cargo test`).
- **Review:** Review the diff for this single step.
- **`Run /speckit.converge` (and `sdd_lint` / `sdd_gate`):** Analyze the current state of the code against the specs and `.sdd` rules. Are error paths covered? Does `photo_desc_core` still compile cleanly for `wasm32`? If anything is missing, new tasks are appended.
- **Repeat:** Repeat implement and converge until all tasks and `sdd_gate` checks pass.

### 5. Quality Assurance & Completion

- **Changelog:** Ensure `CHANGELOG.md` is updated with the completed feature.
- **Push & PR:** Push the feature branch to GitHub and open a Pull Request using the GitHub CLI (`gh pr create`).
- Once CI and `sdd_gate` checks pass, merge into `main`.

---

## 🛠️ Practical Examples

### Example 1: Adding Hardware Detection & VLM Model Selection

You want `photo_desc` to inspect system RAM/VRAM at startup and pick the optimal installed Ollama VLM (`moondream`, `llama3.2-vision:11b`, `qwen2-vl:7b`, or `llama3.2-vision:90b`).

1. **Plan & Specify:** Specify `feature_hardware_model_selection`. SpecDD rules dictate that hardware inspection (`sysinfo`, Apple Unified Memory / GPU detection) belongs in `photo_desc_cli`, while the model-matching heuristic and `/api/tags` response types live in `photo_desc_core`.
2. **Tasks:**
   - Task 1: Define `HardwareCapabilities` and VLM ranking heuristic in `crates/photo_desc_core`.
   - Task 2: Implement native RAM/CPU/GPU probe using `sysinfo` in `crates/photo_desc_cli`.
3. **Implement & Converge:** Build and test each task incrementally, verifying that `photo_desc_core` remains free of OS-specific dependencies.

### Example 2: Adding Image Downscaling Before Base64 Encoding

You want high-resolution photos (24–48 MP) to be scaled down to max 1280px before sending them to Ollama.

1. **Tasks:**
   - Task 1: Implement pure-Rust image resizing (`image` crate) and Base64 encoding inside `crates/photo_desc_core`.
   - Task 2: Wire file reading in `crates/photo_desc_cli` and multipart payload reading in `crates/photo_desc_spin` into the core resizer.
2. **Converge:** Verify with tests and `sdd_gate` that both CLI and Spin targets can invoke the preprocessing pipeline seamlessly.
