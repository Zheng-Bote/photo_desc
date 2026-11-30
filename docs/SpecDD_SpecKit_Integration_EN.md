# Integration Matrix: SpecDD × GitHub Spec Kit for photo_desc

This document defines how architecture specification (SpecDD) and feature specification (GitHub Spec Kit) work together in the `photo_desc` project.

- **SpecDD** → Architecture-First, System-Intent, core module boundaries (`photo_desc_core`, `photo_desc_cli`, `photo_desc_spin`), WASM/Sandbox constraints.
- **Spec Kit** → Feature-First, fast iteration, isolated improvements (e.g., new VLM model heuristic, image downscaling rule, Spin HTTP endpoint, batch folder processing).

## 1. System Level (SpecDD) vs. Feature Level (Spec Kit)

| Level                       | Artifact                                       | Tool     | Purpose                                                |
| --------------------------- | ---------------------------------------------- | -------- | ------------------------------------------------------ |
| **System Intent**           | `.sdd` Specs / Constitution & ADRs             | SpecDD   | Architecture, Crate Layering, Sandbox & WASM Boundaries|
| **System Architecture**     | `docs/konzept_foto_analyse_ollama_rust.md`     | SpecDD   | Core vs. CLI vs. Spin Separation, JSON Schema Contract |
| **System Governance**       | `.sdd` (Must / Must not / Forbids)             | SpecDD   | No host OS dependencies in `core`, strict typed JSON   |
| **Feature Intent**          | Feature Spec (Markdown)                        | SpecKit  | Isolated changes (e.g., VLM model matrix, image resizer)|
| **Feature Planning**        | Plan Document / Issue                          | SpecKit  | Tasks, Scope, Acceptance Criteria                      |
| **Feature Implementation**  | Tasks                                          | SpecKit  | AI-friendly step-by-step implementation                |
| **Feature Changes**         | Deltas                                         | SpecKit  | Versioning of individual features                      |

## 2. Integration Logic (Who Overrides Whom?)

| Area                         | Source  | Rule                                                                                 |
| ---------------------------- | ------- | ------------------------------------------------------------------------------------ |
| **Architecture & Crates**    | SpecDD  | SpecDD is the _Single Source of Truth_.                                              |
| **WASM / Spin Compatibility**| SpecDD  | SpecKit features must never add native-only OS crates (`sysinfo`, NVML) to `core`.   |
| **Model Selection Matrix**   | SpecKit | SpecDD defines selection traits/interfaces; SpecKit defines specific VLM thresholds. |
| **Image Preprocessing**      | SpecKit | SpecDD defines pipeline contract; SpecKit defines downscaling algorithms & formats.  |
| **Structured Output Schema** | SpecDD  | SpecKit may extend optional fields but must not break the core `PhotoAnalysis` JSON. |
| **CLI / Spin Endpoints**     | SpecKit | SpecDD defines crate boundaries; SpecKit defines CLI flags and HTTP routes.          |

## 3. Synchronization Rules (Avoiding Drift)

| Situation                       | Action                                  | Tool     |
| ------------------------------- | --------------------------------------- | -------- |
| New Feature (e.g., VLM Filter)  | SpecKit Spec → Tasks → Implement        | SpecKit  |
| Feature affects Crate Boundary  | SpecKit feature forces `.sdd` update    | SpecDD   |
| Architecture Change             | SpecDD → derive new SpecKit features    | SpecKit  |
| Conflict between Specs          | SpecDD wins                             | SpecDD   |
| New Norms (e.g., Error Handling)| Update SpecDD → adjust SpecKit          | Both     |

## 4. Artifact Mapping for photo_desc

| photo_desc Area          | SpecDD                                | Spec Kit                                      |
| ------------------------ | ------------------------------------- | --------------------------------------------- |
| **`photo_desc_core`**    | ✔ WASM-safe Traits, JSON Schema, API  | ✔ New Prompt Template, Image Resizer Options  |
| **`photo_desc_cli`**     | ✔ Native OS Layering (`sysinfo`/GPU)  | ✔ Batch Directory Processing, Output Formats  |
| **`photo_desc_spin`**    | ✔ WASI / Spin Sandbox Contract        | ✔ HTTP Multipart Upload Endpoint, Config Vars |
| **Hardware Detection**   | ✔ Abstraction & Fallback Contract     | ✔ Apple Unified Memory / NVIDIA VRAM Parsers  |
| **Ollama Client**        | ✔ Structured JSON & `/api/tags` Rules | ✔ Specific VLM Family Matchers (`qwen2-vl`)   |

## 5. Integration Matrix

| Category                | SpecDD | Spec Kit |
| ----------------------- | ------ | -------- |
| System Intent           | ✔      | ✖        |
| Architecture            | ✔      | ✖        |
| Governance / Boundaries | ✔      | ✖        |
| Feature Intent          | ✖      | ✔        |
| Feature Planning        | ✖      | ✔        |
| Feature Implementation  | ✖      | ✔        |
| Drift Control           | ✔      | ✔        |

## 6. Code Quality & Standards Baseline

All Spec Kit features MUST adhere to the strict baseline standards defined in the SpecDD constitution:
- **Language:** All code documentation, rustdoc comments, and inline comments must be in English.
- **Licensing:** Every source file must include the standardized SPDX header (`// SPDX-License-Identifier: Apache-2.0`).
- **Modularity:** Strict separation in the Cargo workspace between `photo_desc_core` (platform-agnostic, Wasm-ready), `photo_desc_cli` (native hardware detection & filesystem), and `photo_desc_spin` (Spin/Wasmtime HTTP component).
- **Structured Outputs:** Responses from Ollama must be validated against the typed `PhotoAnalysis` schema using `serde`.
