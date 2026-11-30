# photo_desc

[![SDD Gate](https://github.com/Zheng-Bote/photo_desc/actions/workflows/sdd.yml/badge.svg)](https://github.com/Zheng-Bote/photo_desc/actions/workflows/sdd.yml)
[![License: Apache-2.0](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](./LICENSE)

**Hardware-aware, privacy-first local photo description and structured JSON keyword extraction written in Rust using local Ollama Vision-Language Models (VLMs).**

`photo_desc` inspects your host hardware (CPU cores, RAM, and Apple Silicon Unified Memory) as well as locally installed Ollama models at startup, automatically selects the most capable Vision-Language Model that fits into memory, downscales high-resolution photos prior to Base64 encoding, and returns a validated, strongly-typed JSON analysis.

---

## ✨ Features

- **Automatic Hardware & VLM Discovery:**
  - Probes host CPU and memory via `sysinfo` (with Apple Silicon Unified Memory awareness).
  - Queries `GET /api/tags` on the local Ollama server, filtering specifically for multimodal models (`capabilities: ["vision"]` or known VLM families such as `qwen2.5vl`, `llama3.2-vision`, `gemma4`, `gemma3`, `minicpm-v`, `llava`, `moondream`).
  - Deterministically picks the best VLM for the detected memory tier (`< 8 GB`, `8–32 GB`, `> 32 GB`).
- **Image Preprocessing & Downscaling:**
  - Automatically resizes oversized photos (e.g., 24–48 MP camera images) to a configurable maximum edge length (default: `1280px` using Lanczos3 filtering) before Base64 JPEG encoding.
- **Structured & Resilient JSON Output (`PhotoAnalysis`):**
  - Extracts detailed scene descriptions along with structured categories:
    - `description`
    - `detected_people`
    - `detected_animals`
    - `location`
    - `landmarks`
    - `architecture`
    - `vegetation`
    - `weather`
    - `time_of_day`
    - `detected_text` (OCR)
    - `keywords`
  - Includes resilient `serde` coercion to gracefully handle VLM variations (e.g., arrays returned instead of strings or single strings instead of lists).
- **Modular Cargo Workspace (Native CLI + Spin / Wasmtime):**
  - `crates/photo_desc_core`: Platform-agnostic, WebAssembly-compatible core library (zero host-OS dependencies).
  - `crates/photo_desc_cli`: Native command-line tool with hardware probing and synchronous Ollama HTTP client.
  - `crates/photo_desc_spin`: Spin / Wasmtime component adapter for serverless HTTP photo analysis pipelines.

---

## 🏗️ Architecture

```text
photo_desc/
├── crates/
│   ├── photo_desc_core/   # Platform-agnostic (WASM-ready): PhotoAnalysis schema,
│   │                      # VLM selection heuristic, image downscaling & Base64, prompt builder
│   ├── photo_desc_cli/    # Native CLI: sysinfo hardware detection, Ollama REST client
│   └── photo_desc_spin/   # Spin / Wasmtime HTTP component adapter
├── docs/                  # Spec-Driven Development (SDD) artifacts (PRD, Tech Spec, Plan, Guides)
├── constitution.md        # SDD Project Constitution
└── sdd.config.yaml        # SDD deterministic verification configuration
```

---

## 🚀 Getting Started

### Prerequisites

1. **Rust Toolchain** (`rustup`, Rust 1.75+ / 2021 edition).
2. **Local [Ollama](https://ollama.com/) instance** running at `http://127.0.0.1:11434` with at least one Vision-Language Model installed, for example:
   ```bash
   # Compact (< 8 GB RAM/VRAM)
   ollama pull moondream:latest

   # Standard (8 - 32 GB RAM/VRAM)
   ollama pull qwen2.5vl:7b
   # or:
   ollama pull llama3.2-vision:11b

   # High-End (> 32 GB RAM/VRAM)
   ollama pull llama3.2-vision:90b
   ```

### Build & Run Tests

```bash
# Run all workspace unit tests
make test

# Build release binaries for macOS (into dist/macos-arm64/ or dist/macos-x86_64/) and WASM (into dist/wasm/)
make all

# Build only macOS native binaries
make build-macos

# Build macOS Universal 2 (arm64 + x86_64) binary via lipo
make build-macos-universal
```

### Usage (`photo_desc_cli`)

#### 1. Inspect Hardware & Selected VLM Only
```bash
cargo run -p photo_desc_cli -- --inspect-only
```
Example output:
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

#### 2. Analyze a Photo
```bash
cargo run -p photo_desc_cli -- --image /path/to/photo.jpg
```

Example output:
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
    "description": "Das Foto zeigt zwei ältere Personen, die auf einer Wiese stehen...",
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

#### 3. CLI Options
```text
Options:
  -i, --image <IMAGE>                Path to the photo file to analyze
      --ollama-url <OLLAMA_URL>      Base URL of the local Ollama server [default: http://127.0.0.1:11434]
      --max-dimension <MAX_DIMENSION> Maximum edge length in pixels before Base64 encoding [default: 1280]
  -m, --model <MODEL>                Explicit VLM model override (skips automatic model selection)
      --inspect-only                 Only inspect local hardware and select the optimal VLM
  -h, --help                         Print help
  -V, --version                      Print version
```

---

## 📐 Spec-Driven Development (SDD)

This repository follows deterministic **Spec-Driven Development** enforced by `sdd`:
- **Constitution:** [`constitution.md`](./constitution.md) defines strict layering, WASM sandbox rules, security constraints, and code standards.
- **Guides:** See [`docs/SDD-Howto_en.md`](./docs/SDD-Howto_en.md) and [`docs/SpecDD_SpecKit_Integration_EN.md`](./docs/SpecDD_SpecKit_Integration_EN.md).
- **Verification:** Run `sdd lint` and `sdd gate pre-merge` before every Pull Request.

---

## 📄 License

Licensed under the **Apache License, Version 2.0**. See [`LICENSE`](./LICENSE) and [`NOTICE`](./NOTICE) for details.
