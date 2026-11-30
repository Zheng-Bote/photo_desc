---
feature: photo-analysis-mvp
status: active
archive-after:
---

# Plan — Rust Workspace, VLM-Auswahl und strukturierte Fotoanalyse (`photo-analysis-mvp`)

Reihenfolge der Umsetzung. Jede Task nennt das Akzeptanzkriterium, auf das sie einzahlt.

## Tasks

- [x] AC-1 Cargo-Workspace und `crates/photo_desc_core` mit `PhotoAnalysis`-Schema (`serde`), Prompt-Builder und Ollama-API-Typen ohne Host-OS-Abhängigkeiten anlegen.
- [x] AC-2 VLM-Filter und speicherbasierte Modellauswahl-Heuristik (`< 8 GB`, `8–24 GB`, `> 32 GB`) in `crates/photo_desc_core` implementieren und testen.
- [x] AC-3 Bild-Downscaling (`image`) und Base64-Vorverarbeitung in `crates/photo_desc_core` implementieren und testen.
- [x] AC-4 Native Hardware-Erkennung (`sysinfo`), Ollama-HTTP-Client und CLI-Steuerung in `crates/photo_desc_cli` implementieren und testen.
- [x] AC-5 Spin-/Wasmtime-kompatible Komponenten-Schnittstelle in `crates/photo_desc_spin` implementieren und testen.
