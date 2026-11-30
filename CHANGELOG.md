# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-11-30

### Added
- **Spec-Driven Development (SDD) Foundation:**
  - Initialized [`constitution.md`](./constitution.md), [`sdd.config.yaml`](./sdd.config.yaml), and GitHub Actions CI gate (`.github/workflows/sdd.yml`).
  - Added architectural concept and SDD integration guides under [`docs/`](./docs/).
  - Added PRD, Tech Spec, and Plan artifacts for `photo-analysis-mvp` (`AC-1` through `AC-5`).
- **`photo_desc_core` Crate (Platform-Agnostic / WASM-Compatible):**
  - Typed `PhotoAnalysis` data model (`serde`) covering scene description, people, animals, location, landmarks, architecture, vegetation, weather, time of day, visible text (OCR), and keywords (`AC-1`).
  - Standardized German prompt builder and JSON response parser (`AC-1`).
  - Deterministic Vision-Language Model (VLM) filtering (supporting Ollama `capabilities: ["vision"]` and multimodal model family patterns) and hardware memory-tier selection (`< 8 GB`, `8–32 GB`, `> 32 GB`) (`AC-2`).
  - Pure-Rust image downscaling (`image` crate, Lanczos3) and Base64 JPEG encoding (`AC-3`).
- **`photo_desc_cli` Crate (Native CLI):**
  - Host CPU, RAM, and Apple Silicon Unified Memory detection via `sysinfo` (`AC-4`).
  - Synchronous Ollama HTTP client (`GET /api/tags` and `POST /api/generate` with `format: "json"`).
  - CLI options `--image`, `--inspect-only`, `--model`, `--max-dimension`, and `--ollama-url`.
- **`photo_desc_spin` Crate (Spin / Wasmtime Adapter):**
  - WebAssembly-safe request builder (`build_spin_analysis_request`) and response validator (`finalize_spin_analysis_response`) wrapping `photo_desc_core` (`AC-5`).
- **Project Documentation & Build Automation:**
  - Added English `README.md`, `CHANGELOG.md`, and Apache-2.0 `NOTICE`.
  - Added `Makefile` for building macOS native (`arm64` / `x86_64`), macOS Universal 2 (`lipo`), and WebAssembly (`wasm32-wasip2`) binaries into `dist/`, with pre-structured targets for Linux (`x86_64` / `arm64`).

### Fixed
- **Resilient VLM JSON Deserialization (#3, #4):**
  - Added flexible `serde` deserializers in `photo_desc_core` to coerce JSON arrays into comma-separated strings for single-string fields and single strings/objects into string vectors for list fields.
