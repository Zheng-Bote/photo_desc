// SPDX-License-Identifier: Apache-2.0

//! Prompt construction and structured JSON response parsing for photo analysis.

use crate::model::{OllamaGenerateRequest, PhotoAnalysis, PhotoDescError};

/// Returns the standardized German analysis prompt instructing the VLM to detect all required
/// visual categories and return strictly valid JSON matching [`PhotoAnalysis`].
pub fn build_analysis_prompt() -> String {
    [
        "Beschreibe dieses Foto möglichst detailliert.",
        "Erkenne:",
        "- Personen (detected_people)",
        "- Tiere (detected_animals)",
        "- Ort (location)",
        "- Sehenswürdigkeiten (landmarks)",
        "- Architektur (architecture)",
        "- Vegetation (vegetation)",
        "- Wetter (weather)",
        "- Tageszeit (time_of_day)",
        "- sichtbare Texte (detected_text)",
        "",
        "Gib zusätzlich Keywords (keywords) aus.",
        "Antworte AUSSCHLIESSLICH als valides JSON-Objekt mit genau folgenden Feldern:",
        "{",
        "  \"description\": \"Detaillierte Beschreibung des Fotos\",",
        "  \"detected_people\": [\"...\"],",
        "  \"detected_animals\": [\"...\"],",
        "  \"location\": \"...\",",
        "  \"landmarks\": [\"...\"],",
        "  \"architecture\": \"...\",",
        "  \"vegetation\": [\"...\"],",
        "  \"weather\": \"...\",",
        "  \"time_of_day\": \"...\",",
        "  \"detected_text\": [\"...\"],",
        "  \"keywords\": [\"...\"]",
        "}",
    ]
    .join("\n")
}

/// Builds a complete [`OllamaGenerateRequest`] for a given VLM model and base64-encoded image.
pub fn build_ollama_generate_request(model: impl Into<String>, base64_image: impl Into<String>) -> OllamaGenerateRequest {
    OllamaGenerateRequest {
        model: model.into(),
        prompt: build_analysis_prompt(),
        images: vec![base64_image.into()],
        format: "json".to_string(),
        stream: false,
    }
}

/// Parses and validates the raw JSON text returned by Ollama into a typed [`PhotoAnalysis`].
/// Also strips optional Markdown code fences if a model wraps its JSON output.
pub fn parse_photo_analysis_json(raw_response: &str) -> Result<PhotoAnalysis, PhotoDescError> {
    let trimmed = raw_response.trim();
    let cleaned = trimmed
        .strip_prefix("```json")
        .or_else(|| trimmed.strip_prefix("```"))
        .map(|s| s.trim_end_matches("```").trim())
        .unwrap_or(trimmed);

    let analysis: PhotoAnalysis = serde_json::from_str(cleaned)?;
    Ok(analysis)
}
