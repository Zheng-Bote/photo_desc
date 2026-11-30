---
status: active
---

# Verfassung — photo_desc

Diese Verfassung enthält die systemweiten, dauerhaften Regeln des Projekts. Feature-Inhalte (User Stories, Tasklisten, Planung) gehören in PRD, Tech Spec und Plan. Jede Änderung einer Regel verweist auf ein ADR unter `docs/adr`.

## Architektur/Layering

1. Das Projekt ist als Cargo-Workspace strukturiert mit strikter Trennung zwischen `crates/photo_desc_core` (plattformunabhängig, WASM-/Spin-kompatibel), `crates/photo_desc_cli` (native Hardware-Erkennung via `sysinfo`/GPU und Dateizugriff) sowie optional `crates/photo_desc_spin` (Spin/Wasmtime HTTP-Komponente).
2. `photo_desc_core` darf keine plattformspezifischen Host-OS-Abhängigkeiten (`sysinfo`, native GPU-Treiber, direktes Dateisystem-Scanning) importieren.
3. Alle Antworten von Ollama müssen über typisierte JSON-Strukturen (`PhotoAnalysis` via `serde`) validiert werden.

## Security

1. Bilddaten werden ausschließlich an die konfigurierte lokale bzw. explizit freigegebene Ollama-Instanz übertragen; es erfolgt keine unautorisierte Übertragung an externe Cloud-Dienste.
2. Vor dem Base64-Encoding und Versand müssen große Bilder zur Vermeidung von DoS-/Speicher-Spitzen skaliert werden.

## Strikte Regeln

1. Jede Quelldatei muss den standardisierten SPDX-Lizenzheader (`// SPDX-License-Identifier: Apache-2.0`) enthalten.
2. Alle Code-Kommentare und Rustdoc-Dokumentationen müssen auf Englisch verfasst sein.
3. Jede Verhaltensänderung erfordert entsprechende Unit- bzw. Integrationstests mit SDD-Testverweisen.
