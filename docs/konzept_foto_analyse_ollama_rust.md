# Konzept & Architektur: Lokale Foto-Analyse mit Rust und Ollama (VLM)

## 1. Ausgangslage & Zielsetzung

Ziel des Projekts ist die automatisierte, datenschutzfreundliche und lokale Analyse von Fotos mittels **Rust** und einer lokalen **Ollama**-Instanz.

### Analyse-Anforderungen
Für jedes Bild soll eine detaillierte Auswertung erfolgen:
- **Detaillierte Beschreibung** des Bildinhalts
- **Spezifische Erkennungsmerkmale:**
  - Personen (Anzahl, Merkmale/Aktivitäten)
  - Tiere (Tierart, Zustand/Aktivität)
  - Ort / Umgebung (z. B. Strand, Gebirge, Innenraum, Stadt)
  - Sehenswürdigkeiten / Landmarken
  - Architektur (Baustil, Gebäudemerkmale)
  - Vegetation / Flora
  - Wetterlage
  - Tageszeit / Lichtverhältnisse
  - Sichtbare Texte (OCR-Funktionalität)
- **Strukturierte Keywords** zur Verschlagwortung (im JSON-Format)

### Technische Randbedingungen
- **Sprache:** Rust
- **Laufzeitumgebung:** Native CLI und optional als **Spin / Wasmtime** WebAssembly-Komponente.
- **Hardware- & Modell-Adaption:** Beim Start soll die verfügbare Hardware (CPU, RAM, GPU/VRAM) ermittelt werden. Anhand der lokal in Ollama vorhandenen Modelle wird automatisch das am besten geeignete Modell ausgewählt.

---

## 2. Architektonische Einschätzung & Verbesserungsvorschläge

### 2.1 Multimodale Modelle (VLM statt reiner LLM)
Reine Sprachmodelle (wie z. B. `llama3.1:8b`, `mistral`, `qwen2.5`) können keine Bilddaten verarbeiten und werfen API-Fehler bei Bildübergabe.

* **Notwendigkeit:** Es müssen explizit **Vision-Language-Modelle (VLMs)** adressiert werden.
* **Typische Modellfamilien in Ollama:**
  * **Ultra-leicht (~2B Parameter, ab 4 GB VRAM/RAM):** `moondream2`
  * **Mittelklasse (~7B–11B Parameter, 8–16 GB VRAM/RAM):** `llama3.2-vision:11b`, `qwen2-vl:7b`, `llava:7b`, `llava:13b`, `minicpm-v`
  * **High-End (~72B–90B Parameter, ab 32–64 GB VRAM/RAM):** `llama3.2-vision:90b`, `qwen2-vl:72b`
* **Empfehlung:** Der Startprozess prüft über `GET /api/tags`, welche Modelle installiert sind, filtert anhand bekannter VLM-Präfixe/Architekturen und wählt nur multimodale Modelle aus.

---

### 2.2 Wasmtime/Spin Sandbox vs. Hardware-Erkennung

WebAssembly (WASI / Spin) läuft in einer streng isolierten Sandbox:
* **Herausforderung:** Ein WASM-Modul hat keinen direkten Zugriff auf Kernel-Hardwareinformationen wie NVIDIA NVML, Apple Metal oder Low-Level CPU-/RAM-Statistiken (z. B. via `sysinfo`).
* **Lösung: Modulare Architektur (Cargo Workspace)**
  
```
photo_desc/
├── crates/
│   ├── photo_desc_core/   # Plattformunabhängig (no_std / wasm-fähig)
│   │                      # Datenmodelle (serde), Ollama HTTP-Client,
│   │                      # Prompt-Templates, Bildkonvertierung (Base64)
│   ├── photo_desc_cli/    # Native Ausführung
│   │                      # Hardware-Detection (sysinfo, GPU/VRAM),
│   │                      # Dateisystemzugriff, interaktive Nutzung
│   └── photo_desc_spin/   # Optionale Spin-Komponente (Wasm)
│                          # HTTP-Endpunkt (Foto-Upload via POST),
│                          # Modellkonfiguration per Umgebungsvariable/Header
```

* **Vorteil:** Die Geschäftslogik und die Ollama-Anbindung sind zu 100 % geteilt. Die Hardware-Erkennung bleibt im nativen CLI-Teil, während die Spin-Komponente als skalierbarer Microservice im Web-Umfeld betrieben werden kann.

---

### 2.3 Vollständig typisiertes JSON Schema (Structured Output)

Die Anforderung *"Beschreibe das Foto und gib zusätzlich Keywords als JSON aus"* führt bei LLMs häufig zu Parsing-Problemen (z. B. Markdown-Codeblöcke im Fließtext, unvollständige JSON-Klammern).

* **Verbesserung:** Ollama unterstützt **Structured Outputs** (`format: "json"` oder JSON-Schema).
* Das Modell liefert die **gesamte Antwort** als valides JSON, wobei die Fließtext-Beschreibung einfach ein Datenfeld ist:

```json
{
  "description": "Ein sonniger Strandabschnitt mit klarem, blauem Wasser...",
  "detected_people": ["Eine Person im Hintergrund beim Schwimmen"],
  "detected_animals": ["Zwei Möwen am Strand"],
  "location": "Mittelmeer-Küste",
  "landmarks": [],
  "architecture": "Ein weißer Leuchtturm im Hintergrund",
  "vegetation": ["Vereinzelt Dünengras und Pinien"],
  "weather": "Klar, sonnig",
  "time_of_day": "Vormittag",
  "detected_text": ["Schild: Strandabschnitt 4"],
  "keywords": ["strand", "meer", "sommer", "leuchtturm", "sonne", "urlaub"]
}
```

* **Vorteil in Rust:** Kann direkt und verlustfrei mit `serde_json` in ein Rust-`struct` deserialisiert werden.

---

### 2.4 Bild-Vorverarbeitung & Skalierung

Moderne Kamera- und Smartphone-Fotos besitzen oft Auflösungen von 24 bis 48 Megapixeln (Dateigröße 10–30 MB).
* Das unkomprimierte Enkodieren nach Base64 erzeugt riesige HTTP-Payloads und verlangsamt die Inferenz drastisch.
* **Empfehlung:** Vor der Übertragung an Ollama wird das Bild mit dem Rust-Crate `image` auf eine maximale Kantenlänge herunterskaliert (z. B. 1024px bis 1536px, JPEG/WebP-Qualität 80–85 %).
* **Ergebnis:** Nahezu identische Erkennungsleistung bei bis zu 5- bis 10-fach geringerer Latenz und minimalem RAM-Verbrauch.

---

## 3. Dynamische Hardware-Erkennung & Modellauswahl

### 3.1 Heuristik

1. **Hardware-Audit beim Start (Native CLI):**
   * **RAM-Größe & freier Speicher:** Ermittlung über `sysinfo`.
   * **Apple Silicon Unified Memory:** Auf macOS teilt sich die GPU den Systemspeicher mit der CPU. Ein Mac mit 36 GB RAM kann problemlos Modelle bis ~24 GB VRAM laden.
   * **Diskrete GPUs (NVIDIA):** Prüfung verfügbarer VRAM-Ressourcen.
2. **Abfrage lokaler Ollama-Modelle:**
   * Abruf über `GET http://localhost:11434/api/tags`.
   * Filterung nach Vision-Modellen anhand von Modellnamen / -familien.
3. **Auswahlmatrix:**

| Verfügbarer Speicher (RAM / VRAM) | Bevorzugtes Modell              | Fallback / Alternative      |
| :-------------------------------- | :------------------------------ | :-------------------------- |
| **< 8 GB**                        | `moondream:latest` (~1.8B)      | `llava:7b` (Q4 quantisiert) |
| **8 GB – 24 GB**                  | qwen2-vl:7b`, `minicpm-v:latest | llama3.2-vision:11b         |
| **> 32 GB**                       | qwen2-vl:72b                    | llama3.2-vision:90b         |

*Sollte kein Vision-Modell installiert sein, bricht das Tool mit einer verständlichen Meldung ab und schlägt den passenden `ollama pull`-Befehl für die ermittelte Hardware vor.*

---

## 4. Technische Implementierung in Rust

### 4.1 Empfohlene Crates

```toml
[dependencies]
# Serialisierung & Datenmodelle
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"

# HTTP Client (für Native)
reqwest = { version = "0.12", features = ["json", "multipart"] }
tokio = { version = "1", features = ["full"] }

# Bildverarbeitung & Base64
image = { version = "0.25", default-features = false, features = ["jpeg", "png", "webp"] }
base64 = "0.22"

# Hardware-Erkennung (nur für Native CLI)
sysinfo = "0.32"

# CLI Parsing
clap = { version = "4.5", features = ["derive"] }
```

### 4.2 Datenstruktur für die Analyse (`photo_desc_core`)

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhotoAnalysis {
    pub description: String,
    
    #[serde(default)]
    pub detected_people: Vec<String>,
    
    #[serde(default)]
    pub detected_animals: Vec<String>,
    
    pub location: Option<String>,
    
    #[serde(default)]
    pub landmarks: Vec<String>,
    
    pub architecture: Option<String>,
    
    #[serde(default)]
    pub vegetation: Vec<String>,
    
    pub weather: Option<String>,
    pub time_of_day: Option<String>,
    
    #[serde(default)]
    pub detected_text: Vec<String>,
    
    #[serde(default)]
    pub keywords: Vec<String>,
}
```

### 4.3 Prompt-Design für strukturierte JSON-Ausgabe

```text
Du bist ein Experte für detaillierte Bildanalyse.
Analysiere das übergebene Bild sorgfältig und gib das Ergebnis AUSSCHLIESSLICH als valides JSON zurück.

Erfasse folgende Aspekte:
- description: Eine detaillierte deutsche Beschreibung der gesamten Szene.
- detected_people: Liste sichtbarer Personen und deren Aktivitäten/Aussehen.
- detected_animals: Liste sichtbarer Tiere.
- location: Vermuteter oder erkennbarer Ort/Umgebungstyp.
- landmarks: Bekannte Sehenswürdigkeiten oder markante Wegpunkte.
- architecture: Baustil und Besonderheiten von Gebäuden.
- vegetation: Erkennbare Pflanzen, Bäume und Naturmerkmale.
- weather: Wetterbedingungen (sonnig, bewölkt, Regen, etc.).
- time_of_day: Tageszeit (Morgen, Mittag, Abend, Nacht, Dämmerung).
- detected_text: Alle lesbaren Texte, Beschriftungen oder Schilder.
- keywords: Eine Liste relevanter Schlagwörter (Tags) zur Katalogisierung.

Antworte nur im vorgegebenen JSON-Format ohne zusätzlichen Fließtext oder Markdown-Formatierung.
```

---

## 5. Zusammenfassung & Nächste Schritte

1. **Workspace anlegen:** Trennung in `core` (Wasm-kompatibel) und `cli` (mit Hardware-Erkennung).
2. **Hardware-Detektor & Ollama-Client implementieren:**
   - Auslesen von System-RAM.
   - Abfrage von `/api/tags` und Bestimmung des besten Modells.
3. **Pipeline aufbauen:**
   - Bild laden -> auf max. 1280px skalieren -> Base64 kodieren.
   - Ollama API aufrufen (mit Structured Output).
   - JSON parsen und als strukturierte Konsolenausgabe oder Exportdatei ausgeben.
