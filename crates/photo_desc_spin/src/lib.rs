// SPDX-License-Identifier: Apache-2.0

//! Spin / Wasmtime component adapter for `photo_desc`.
//!
//! Because WebAssembly sandboxes restrict direct kernel/hardware probing, this component accepts
//! a declarative memory budget (or explicit model name) alongside raw image bytes, delegates
//! image downscaling, VLM selection, and prompt generation to `photo_desc_core`, and validates
//! the Ollama response into a structured [`PhotoAnalysis`] payload.

use photo_desc_core::{
    build_ollama_generate_request, parse_photo_analysis_json, preprocess_image_to_base64,
    select_best_vlm, HardwareProfile, OllamaGenerateRequest, OllamaGenerateResponse,
    OllamaModelInfo, PhotoAnalysis, PhotoDescError, DEFAULT_MAX_DIMENSION,
};
use serde::{Deserialize, Serialize};

/// Configuration passed to the Spin/Wasmtime component via environment or request headers.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpinComponentConfig {
    /// Configured memory budget in GB on the host running Ollama.
    pub host_memory_gb: f64,
    /// Optional explicit VLM model override.
    pub explicit_model: Option<String>,
    /// Maximum image edge length in pixels before Base64 encoding.
    pub max_dimension: u32,
}

impl Default for SpinComponentConfig {
    fn default() -> Self {
        Self {
            host_memory_gb: 16.0,
            explicit_model: None,
            max_dimension: DEFAULT_MAX_DIMENSION,
        }
    }
}

/// Prepared outbound Ollama request created inside the Spin/Wasmtime handler.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpinPreparedRequest {
    /// Selected VLM model name.
    pub selected_model: String,
    /// Original image dimensions `(width, height)`.
    pub original_dimensions: (u32, u32),
    /// Resized image dimensions `(width, height)`.
    pub resized_dimensions: (u32, u32),
    /// Outbound JSON payload for Ollama `POST /api/generate`.
    pub ollama_request: OllamaGenerateRequest,
}

/// Builds a Spin/Wasmtime-safe outbound Ollama request from raw uploaded image bytes,
/// component configuration, and the list of available Ollama models.
pub fn build_spin_analysis_request(
    config: &SpinComponentConfig,
    installed_models: &[OllamaModelInfo],
    image_bytes: &[u8],
) -> Result<SpinPreparedRequest, PhotoDescError> {
    let selected_model = if let Some(ref model) = config.explicit_model {
        model.clone()
    } else {
        let virtual_hw = HardwareProfile {
            cpu_brand: "WASM Host".to_string(),
            cpu_cores: 1,
            total_memory_gb: config.host_memory_gb,
            available_memory_gb: config.host_memory_gb,
            unified_memory: false,
        };
        select_best_vlm(&virtual_hw, installed_models)?.name
    };

    let preprocessed = preprocess_image_to_base64(image_bytes, config.max_dimension)?;
    let ollama_request =
        build_ollama_generate_request(&selected_model, preprocessed.base64_jpeg);

    Ok(SpinPreparedRequest {
        selected_model,
        original_dimensions: (preprocessed.original_width, preprocessed.original_height),
        resized_dimensions: (preprocessed.resized_width, preprocessed.resized_height),
        ollama_request,
    })
}

/// Completes the Spin/Wasmtime request lifecycle by validating the raw Ollama `/api/generate`
/// response body and returning a structured [`PhotoAnalysis`].
pub fn finalize_spin_analysis_response(
    ollama_response_body: &str,
) -> Result<PhotoAnalysis, PhotoDescError> {
    let generate_resp: OllamaGenerateResponse = serde_json::from_str(ollama_response_body)?;
    parse_photo_analysis_json(&generate_resp.response)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    // photo-analysis-mvp AC-5: Spin/Wasmtime component builds VLM request and parses structured analysis response
    #[test]
    fn test_spin_component_request_flow() {
        // Generate a tiny valid 4x4 PNG image in memory.
        let mut png_buf = Cursor::new(Vec::new());
        let img = image::DynamicImage::new_rgb8(4, 4);
        img.write_to(&mut png_buf, image::ImageFormat::Png)
            .expect("write test PNG");

        let config = SpinComponentConfig {
            host_memory_gb: 16.0,
            explicit_model: None,
            max_dimension: 1280,
        };
        let models = vec![
            OllamaModelInfo {
                name: "llama3.1:8b".to_string(),
                size: 4_700_000_000,
                capabilities: vec![],
            },
            OllamaModelInfo {
                name: "qwen2-vl:7b".to_string(),
                size: 5_200_000_000,
                capabilities: vec!["vision".to_string()],
            },
        ];

        let prepared = build_spin_analysis_request(&config, &models, &png_buf.into_inner())
            .expect("build Spin request");
        assert_eq!(prepared.selected_model, "qwen2-vl:7b");
        assert_eq!(prepared.ollama_request.format, "json");
        assert!(!prepared.ollama_request.stream);
        assert_eq!(prepared.ollama_request.images.len(), 1);

        let simulated_ollama_http_body = serde_json::json!({
            "model": "qwen2-vl:7b",
            "done": true,
            "response": serde_json::json!({
                "description": "Hafenansicht in Hamburg bei Dämmerung.",
                "detected_people": ["Passanten auf der Promenade"],
                "detected_animals": ["Möwe im Flug"],
                "location": "Hamburg, Deutschland",
                "landmarks": ["Elbphilharmonie"],
                "architecture": "Moderne Glasfassade auf historischem Backsteinspeicher",
                "vegetation": [],
                "weather": "Leicht bewölkt",
                "time_of_day": "Abenddämmerung",
                "detected_text": ["Platz der Deutschen Einheit"],
                "keywords": ["hamburg", "elbphilharmonie", "hafen", "architektur"]
            }).to_string()
        })
        .to_string();

        let analysis = finalize_spin_analysis_response(&simulated_ollama_http_body)
            .expect("finalize Spin response");
        assert_eq!(analysis.landmarks, vec!["Elbphilharmonie"]);
        assert_eq!(analysis.location.as_deref(), Some("Hamburg, Deutschland"));
        assert_eq!(analysis.keywords.len(), 4);
    }
}
