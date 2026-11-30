---
feature: photo-analysis-mvp
status: active
archive-after:
touches:
  - .gitignore
  - Makefile
  - README.md
  - CHANGELOG.md
  - NOTICE
  - docs/img/**
  - Cargo.toml
  - Cargo.lock
  - crates/photo_desc_core/**
  - crates/photo_desc_cli/**
  - crates/photo_desc_spin/**
---

# Tech Spec — Rust Workspace, VLM-Auswahl und strukturierte Fotoanalyse (`photo-analysis-mvp`)

Setzt das PRD `docs/prd/photo-analysis-mvp.md` um. Die Verfassung hat Vorrang; diese Tech Spec darf sie präzisieren, nie lockern.

## Architektur

Der Cargo-Workspace gliedert sich gemäß Verfassung in drei Crates:

1. `crates/photo_desc_core`:
   - Plattformunabhängige Kernbibliothek ohne Host-OS-Abhängigkeiten (`sysinfo` ist hier verboten).
   - Enthält das `PhotoAnalysis`-Schema, Ollama-Request/Response-Typen (`/api/tags`, `/api/generate`), die deterministische VLM-Auswahl-Heuristik (`select_best_vlm`) und die Bild-Vorverarbeitung (`preprocess_image_to_base64`).
2. `crates/photo_desc_cli`:
   - Native Konsolenanwendung (`clap`), die mit `sysinfo` CPU-Kerne und verfügbaren Arbeitsspeicher (RAM/Unified Memory) ermittelt.
   - Ruft `GET /api/tags` der lokalen Ollama-Instanz auf, wählt über `photo_desc_core` das beste Vision-Modell, skaliert das Eingabebild, sendet den Request an `POST /api/generate` (`format: "json"`) und gibt das validierte `PhotoAnalysis`-JSON aus.
3. `crates/photo_desc_spin`:
   - Wasmtime-/Spin-kompatible Komponentenbibliothek, die HTTP-Anfragen mit Bilddaten und optionalen Hardware-/Modell-Parametern entgegennimmt, `photo_desc_core` zur Vorverarbeitung und Payload-Erstellung nutzt und die Antwort validiert.

## Schnittstellen

- **Ollama REST API:**
  - `GET /api/tags`: Liefert installierte Modelle (`OllamaTagsResponse`).
  - `POST /api/generate`: Akzeptiert `model`, `prompt`, `images` (Base64-Liste), `format: "json"`, `stream: false`.
- **CLI (`photo_desc_cli`):**
  - `photo_desc_cli --image <PATH> [--ollama-url <URL>] [--max-dimension <PX>] [--model <OVERRIDE>]`
- **Spin (`photo_desc_spin`):**
  - `build_spin_analysis_request` / HTTP-Handler-Fassade für Spin/Wasmtime.

## Datenmodell

- `PhotoAnalysis`:
  - `description: String`
  - `detected_people: Vec<String>`
  - `detected_animals: Vec<String>`
  - `location: Option<String>`
  - `landmarks: Vec<String>`
  - `architecture: Option<String>`
  - `vegetation: Vec<String>`
  - `weather: Option<String>`
  - `time_of_day: Option<String>`
  - `detected_text: Vec<String>`
  - `keywords: Vec<String>`
- `HardwareProfile`:
  - `cpu_brand: String`
  - `cpu_cores: usize`
  - `total_memory_gb: f64`
  - `available_memory_gb: f64`
  - `unified_memory: bool`

## Umsetzung der Akzeptanzkriterien

| AC | Umsetzung | Test |
|---|---|---|
| AC-1 | `crates/photo_desc_core/src/model.rs`, `prompt.rs` | `test_photo_analysis_schema_and_prompt` |
| AC-2 | `crates/photo_desc_core/src/selector.rs` | `test_vlm_selection_by_hardware_tiers` |
| AC-3 | `crates/photo_desc_core/src/image_prep.rs` | `test_image_downscaling_and_base64` |
| AC-4 | `crates/photo_desc_cli/src/hardware.rs`, `main.rs` | `test_cli_hardware_detection_and_pipeline` |
| AC-5 | `crates/photo_desc_spin/src/lib.rs` | `test_spin_component_request_flow` |

## Sicherheit

- Bilder werden ausschließlich an die konfigurierte lokale Ollama-URL (Standard `http://127.0.0.1:11434`) gesendet.
- Jedes Bild wird vor der Base64-Serialisierung auf `max_dimension` (Standard 1280px) begrenzt, um Speicher- und Payload-Spitzen zu verhindern.

## Offene Punkte

- Keine offenen Punkte für den MVP-Umfang.
