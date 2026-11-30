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

# PRD — Rust Workspace, VLM-Auswahl und strukturierte Fotoanalyse (`photo-analysis-mvp`)

## Problem

Lokale Fotos sollen datenschutzkonform über eine lokal installierte Ollama-Instanz detailliert beschrieben und strukturiert als JSON verschlagwortet werden. Dabei können ausschließlich multimodale Vision-Language-Modelle (VLMs) Bilder verarbeiten. Zudem muss die Modellauswahl an die verfügbare Hardware (RAM/VRAM) angepasst sein und die Kernlogik sowohl nativ (CLI) als auch in einer isolierten WebAssembly-Umgebung (Spin/Wasmtime) funktionieren.

## Ziel

Ein modularer Rust Cargo-Workspace (`photo_desc_core`, `photo_desc_cli`, `photo_desc_spin`), der beim Start die Hardware und lokal verfügbaren Ollama-Modelle prüft, das geeignetste VLM wählt, Bilder vorab skaliert und eine validierte JSON-Analyse mit Beschreibung, Erkennungsmerkmalen und Keywords liefert.

## Nutzer

- Entwickler und Endanwender, die lokale Fotos automatisiert über CLI oder einen lokalen Spin/Wasmtime-HTTP-Dienst katalogisieren und verschlagworten möchten.

## Umfang

- Cargo-Workspace mit drei Crates: `crates/photo_desc_core`, `crates/photo_desc_cli`, `crates/photo_desc_spin`
- Typisiertes `PhotoAnalysis`-Datenmodell (`serde`) und System-Prompt für strukturierte JSON-Antworten
- Deterministische VLM-Filterung und Hardware-Speicher-Heuristik (`< 8 GB`, `8–24 GB`, `> 32 GB`)
- Bild-Downscaling und Base64-Kodierung
- Native Hardware-Erkennung (`sysinfo`) und Ollama-HTTP-Anbindung in `photo_desc_cli`
- Spin/Wasmtime-kompatible Handler-Schnittstelle in `photo_desc_spin`

## Nicht-Ziele

- EXIF-Metadaten-Extraktion oder GPS-Reverse-Geocoding
- Anbindung externer Cloud-LLM-Anbieter
- Automatisches Herunterladen (`ollama pull`) nicht installierter Modelle ohne Nutzerinteraktion

## Akzeptanzkriterien

- **AC-1** `photo_desc_core` stellt das typisierte `PhotoAnalysis`-Schema (`serde`) für alle geforderten Merkmale (Beschreibung, Personen, Tiere, Ort, Sehenswürdigkeiten, Architektur, Vegetation, Wetter, Tageszeit, sichtbare Texte, Keywords) sowie das Prompt-Template bereit und kompiliert ohne Host-OS-Abhängigkeiten.
- **AC-2** Die Modellauswahl-Heuristik in `photo_desc_core` filtert aus einer Ollama-Modellliste (`/api/tags`) nur Vision-fähige Modelle (VLMs) heraus und wählt anhand des verfügbaren Speichers (`< 8 GB`, `8–24 GB`, `> 32 GB`) deterministisch das bestgeeignete Modell aus.
- **AC-3** Die Bild-Vorverarbeitung in `photo_desc_core` skaliert Bilder vor dem Versand auf eine konfigurierbare maximale Kantenlänge (Standard: 1280px) herunter und kodiert sie als Base64-String.
- **AC-4** `photo_desc_cli` ermittelt beim Start die lokale Hardware (CPU/RAM via `sysinfo`), wählt aus den lokal verfügbaren Ollama-Modellen das beste VLM und gibt die Fotoanalyse als strukturiertes JSON aus.
- **AC-5** `photo_desc_spin` stellt eine Spin/Wasmtime-kompatible Komponente bereit, die `photo_desc_core` für die HTTP-basierte Bildanalyse einbindet.
