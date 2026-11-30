# photo_desc

[![SDD Gate](https://github.com/Zheng-Bote/photo_desc/actions/workflows/sdd.yml/badge.svg)](https://github.com/Zheng-Bote/photo_desc/actions/workflows/sdd.yml)
[![License: Apache-2.0](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](./LICENSE)

**Hardware-aware, privacy-first local photo description and structured JSON keyword extraction written in Rust using local Ollama Vision-Language Models (VLMs).**

`photo_desc` inspects your host hardware (CPU cores, RAM, and Apple Silicon Unified Memory) as well as locally installed Ollama models at startup, automatically selects the most capable Vision-Language Model that fits into memory, downscales high-resolution photos prior to Base64 encoding, and returns a validated, strongly-typed JSON analysis.

---

## ✨ Key Features

- **Automatic Hardware & VLM Discovery:**
  - Probes host CPU and memory via `sysinfo` (with Apple Silicon Unified Memory awareness).
  - Queries `GET /api/tags` on the local Ollama server, filtering specifically for multimodal models (`capabilities: ["vision"]` or known VLM families such as `qwen2.5vl`, `llama3.2-vision`, `gemma4`, `gemma3`, `minicpm-v`, `llava`, `moondream`).
  - Deterministically selects the optimal VLM for the detected memory tier (`< 8 GB`, `8–32 GB`, `> 32 GB`).
- **Image Preprocessing & Downscaling:**
  - Automatically resizes oversized photos (e.g., 24–48 MP smartphone/camera images) to a configurable maximum edge length (default: `1280px` using Lanczos3 filtering) before Base64 JPEG encoding.
- **Structured & Resilient JSON Output (`PhotoAnalysis`):**
  - Extracts detailed German scene descriptions along with structured categories:
    - `description` (detailed scene narrative)
    - `detected_people` (persons, appearance, activities)
    - `detected_animals` (animals, species, activities)
    - `location` (environment or recognizable place)
    - `landmarks` (sights, monuments, points of interest)
    - `architecture` (architectural style and building features)
    - `vegetation` (plants, trees, flora)
    - `weather` (weather conditions)
    - `time_of_day` (lighting and time of day)
    - `detected_text` (visible text, signs, inscriptions / OCR)
    - `keywords` (tags for cataloging and search)
  - Includes resilient `serde` coercion to gracefully normalize VLM output variations (e.g., arrays returned instead of strings or single strings instead of lists).
- **Modular Cargo Workspace (Native CLI + Spin / Wasmtime):**
  - `crates/photo_desc_core`: Platform-agnostic, WebAssembly-compatible core library (zero host-OS dependencies).
  - `crates/photo_desc_cli`: Native command-line binary with hardware probing and synchronous Ollama HTTP client.
  - `crates/photo_desc_spin`: Spin / Wasmtime component adapter (`cdylib` + `rlib`) for serverless HTTP photo analysis pipelines.

---

## 🏗️ Workspace & Distribution Architecture

```text
photo_desc/
├── crates/
│   ├── photo_desc_core/   # Platform-agnostic (WASM-ready): PhotoAnalysis schema,
│   │                      # VLM selection heuristic, image downscaling & Base64, prompt builder
│   ├── photo_desc_cli/    # Native CLI: sysinfo hardware detection, Ollama REST client
│   └── photo_desc_spin/   # Spin / Wasmtime HTTP component adapter
├── dist/                  # Staged release binaries created by Makefile (git-ignored)
│   ├── macos-arm64/       # photo_desc, photo_desc_cli, libphoto_desc_spin.dylib
│   ├── macos-x86_64/      # Intel macOS binaries
│   ├── macos-universal/   # Universal 2 (arm64 + x86_64) fat binaries via lipo
│   ├── wasm/              # photo_desc_spin.wasm (wasm32-wasip2)
│   └── linux-{x86_64,arm64}/ # Prepared Linux target outputs
├── docs/                  # Spec-Driven Development (SDD) artifacts (PRD, Tech Spec, Plan, Guides)
├── Makefile               # Cross-architecture build & verification automation
├── constitution.md        # SDD Project Constitution
└── sdd.config.yaml        # SDD deterministic verification configuration
```

---

## 🧠 VLM Memory-Tier Selection Matrix

At startup, `photo_desc` calculates the effective memory budget (accounting for Unified Memory on Apple Silicon) and selects the highest-ranked installed VLM for that tier:

| Tier | Effective RAM / VRAM | Preferred Installed VLM Order | Fallback Recommendation (`ollama pull`) |
| :--- | :--- | :--- | :--- |
| **Compact** | `< 8 GB` | `moondream` → `minicpm-v` → `qwen2.5vl:7b` / `llava:7b` | `moondream:latest` |
| **Standard** | `8 GB – 32 GB` | `llama3.2-vision:11b` → `qwen2.5vl:7b` / `qwen2-vl:7b` → `gemma4:12b` / `gemma3` → `minicpm-v` → `llava` | `llama3.2-vision:11b` |
| **High-End** | `> 32 GB` | `llama3.2-vision:90b` → `qwen2.5vl:72b` / `qwen2-vl:72b` → Standard tier models | `llama3.2-vision:90b` |

---

## 🛠️ Building with the `Makefile`

### Prerequisites

1. **Rust Toolchain** (`rustup`, Rust 1.75+ / 2021 edition).
   - Optional WebAssembly target for Spin/Wasmtime: `rustup target add wasm32-wasip2`
2. **Local [Ollama](https://ollama.com/) instance** running at `http://127.0.0.1:11434` with at least one Vision-Language Model pulled (e.g., `ollama pull qwen2.5vl:7b`).

### Make Targets Overview

```bash
# Display all available targets and detected host architecture
make help
```

#### 1. Build All Default Targets (Host OS + WASM)
```bash
make all
```
On an Apple Silicon Mac, this builds:
- `dist/macos-arm64/photo_desc` & `dist/macos-arm64/photo_desc_cli`
- `dist/macos-arm64/libphoto_desc_spin.dylib`
- `dist/wasm/photo_desc_spin.wasm` (`wasm32-wasip2`)

#### 2. macOS Build Targets
```bash
# Build for the current macOS architecture (arm64 or x86_64)
make build-macos

# Explicitly build for Apple Silicon (aarch64-apple-darwin) -> dist/macos-arm64/
make build-macos-arm64

# Explicitly build for Intel Macs (x86_64-apple-darwin) -> dist/macos-x86_64/
make build-macos-x86_64

# Build Universal 2 binaries (arm64 + x86_64 combined via lipo) -> dist/macos-universal/
make build-macos-universal
```

#### 3. WebAssembly (Spin / Wasmtime) Target
```bash
# Build the Spin/Wasmtime component (default: WASM_TARGET=wasm32-wasip2) -> dist/wasm/
make build-wasm
```

#### 4. Linux Build Targets (Native or Cross-Compilation)
The `Makefile` is pre-structured for Linux (`x86_64-unknown-linux-gnu` and `aarch64-unknown-linux-gnu`):
```bash
# On a native Linux host:
make build-linux
make build-linux-x86_64
make build-linux-arm64

# Cross-compiling from macOS using cargo-zigbuild:
make build-linux-x86_64 CARGO_LINUX_BUILD="cargo zigbuild"
make build-linux-arm64  CARGO_LINUX_BUILD="cargo zigbuild"
```

#### 5. Testing, SDD Verification & Cleanup
```bash
# Run all workspace unit tests
make test

# Run SDD linter and pre-merge gate checks
make sdd

# Clean target/ and dist/ directories
make clean
```

---

## 🚀 Usage Examples

After running `make build-macos` (or `make all`), you can invoke the binary directly from `./dist/macos-arm64/photo_desc` (or via `cargo run -p photo_desc_cli --`).

### CLI Flags Reference
```text
Usage: photo_desc [OPTIONS]

Options:
  -i, --image <IMAGE>                 Path to the photo file to analyze
      --ollama-url <OLLAMA_URL>       Base URL of the local Ollama server [default: http://127.0.0.1:11434]
      --max-dimension <MAX_DIMENSION> Maximum edge length in pixels before Base64 encoding [default: 1280]
  -m, --model <MODEL>                 Explicit VLM model override (skips automatic model selection)
      --inspect-only                  Only inspect local hardware and select the optimal VLM
  -h, --help                          Print help
  -V, --version                       Print version
```

---

### Example 1: Inspect Host Hardware & Auto-Selected VLM (`--inspect-only`)

Check which hardware profile `photo_desc` detects and which installed Ollama VLM it picks without analyzing an image:

```bash
./dist/macos-arm64/photo_desc --inspect-only
```

Output:
```json
{
  "hardware": {
    "cpu_brand": "Apple M1 Max",
    "cpu_cores": 10,
    "total_memory_gb": 32.0,
    "available_memory_gb": 24.0,
    "unified_memory": true
  },
  "selected_model": "qwen2.5vl:7b"
}
```

---

### Example 2: Standard Photo Analysis (Automatic VLM Selection)

Analyze a local photo using the automatically selected VLM and default `1280px` downscaling:

```bash
./dist/macos-arm64/photo_desc --image data/2025-01-01_161231_001.jpg
```

Output:
```json
{
  "hardware": {
    "cpu_brand": "Apple M1 Max",
    "cpu_cores": 10,
    "total_memory_gb": 32.0,
    "available_memory_gb": 24.0,
    "unified_memory": true
  },
  "selected_model": "qwen2.5vl:7b",
  "analysis": {
    "description": "Das Foto zeigt zwei ältere Personen, die auf einer Wiese stehen. Die Person links trägt eine Jacke mit einem Blumenmuster und graue Hosen, während die Person rechts eine Jacke, ein Hemd und eine Kappe trägt und einen Stock hält. Im Hintergrund sind Hügel und Bäume zu sehen, und das Wetter scheint klar und sonnig zu sein. Die Szene wirkt friedlich und entspannt.",
    "detected_people": [
      "Person links",
      "Person rechts"
    ],
    "detected_animals": [],
    "location": "Wiese",
    "landmarks": [],
    "architecture": null,
    "vegetation": [
      "Hügel",
      "Bäume"
    ],
    "weather": "Klar und sonnig",
    "time_of_day": "Tag",
    "detected_text": [],
    "keywords": [
      "Ältere Personen",
      "Wiese",
      "Hügel",
      "Bäume",
      "Sonnenlicht",
      "Frieden"
    ]
  }
}
```

---

### Example 3: Explicitly Override the VLM Model (`--model`)

If you have multiple vision models installed (e.g. `qwen2.5vl:7b` and `gemma4:12b`) and want to force a specific model:

```bash
./dist/macos-arm64/photo_desc \
  --image data/2025-01-01_161231_001.jpg \
  --model gemma4:12b
```

---

### Example 4: Adjust Image Downscaling Resolution (`--max-dimension`)

For photos containing fine small-print text (OCR) or distant architectural details, increase `--max-dimension` (e.g. to `1920px`). For faster inference on low-power machines, lower it (e.g. to `768px`):

```bash
# Higher detail for OCR / street signs
./dist/macos-arm64/photo_desc \
  --image data/street_sign.jpg \
  --max-dimension 1920

# Ultra-fast thumbnail analysis
./dist/macos-arm64/photo_desc \
  --image data/vacation.jpg \
  --max-dimension 768
```

---

### Example 5: Query a Custom or Local-Network Ollama Server (`--ollama-url`)

If Ollama is running on a different port or a dedicated workstation in your local network:

```bash
./dist/macos-arm64/photo_desc \
  --image data/photo.jpg \
  --ollama-url http://192.168.1.50:11434
```

---

### Example 6: Filter Output with `jq` & Batch-Generate Sidecar JSON Files

Extract only the keywords array or description using `jq`:

```bash
# Print only the extracted keywords
./dist/macos-arm64/photo_desc --image data/2025-01-01_161231_001.jpg | jq '.analysis.keywords'

# Batch-process all JPEGs in a folder into <photo>.json sidecar files
for img in data/*.jpg; do
  echo "Analyzing $img..."
  ./dist/macos-arm64/photo_desc --image "$img" > "${img%.jpg}.json"
done
```

---

### Example 7: Embedding `photo_desc_spin` in a Spin / Wasmtime Component

In a sandboxed WebAssembly handler (`crates/photo_desc_spin`), host hardware probing is replaced by declarative configuration (`SpinComponentConfig`):

```rust
use photo_desc_core::OllamaModelInfo;
use photo_desc_spin::{
    build_spin_analysis_request, finalize_spin_analysis_response, SpinComponentConfig,
};

fn handle_photo_upload(image_bytes: &[u8], installed_models: &[OllamaModelInfo]) {
    let config = SpinComponentConfig {
        host_memory_gb: 24.0,
        explicit_model: None,
        max_dimension: 1280,
    };

    // 1. Select best VLM, downscale image, and build Ollama JSON request payload
    let prepared = build_spin_analysis_request(&config, installed_models, image_bytes)
        .expect("valid image and VLM selection");

    // 2. Forward `prepared.ollama_request` to Ollama `POST /api/generate` via WASI outbound HTTP
    // let raw_ollama_response = wasi_http_post("/api/generate", &prepared.ollama_request);

    // 3. Parse and validate the Ollama response into a typed PhotoAnalysis struct
    // let analysis = finalize_spin_analysis_response(&raw_ollama_response).unwrap();
}
```

---

## 📐 Spec-Driven Development (SDD)

This repository follows deterministic **Spec-Driven Development** enforced by `sdd`:
- **Constitution:** [`constitution.md`](./constitution.md) defines strict crate layering, WASM sandbox boundaries, security rules, and code standards.
- **Guides:** See [`docs/SDD-Howto_en.md`](./docs/SDD-Howto_en.md) and [`docs/SpecDD_SpecKit_Integration_EN.md`](./docs/SpecDD_SpecKit_Integration_EN.md).
- **Verification:** Run `make sdd` (`sdd lint` and `sdd gate pre-merge`) before every Pull Request.

---

## 📄 License

Licensed under the **Apache License, Version 2.0**. See [`LICENSE`](./LICENSE) and [`NOTICE`](./NOTICE) for details.
