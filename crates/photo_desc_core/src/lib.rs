// SPDX-License-Identifier: Apache-2.0

//! Platform-agnostic core crate for `photo_desc`.
//!
//! Provides the typed [`PhotoAnalysis`] JSON schema, prompt templates, hardware-tier VLM selection
//! heuristic, and pure-Rust image downscaling + Base64 encoding. Compatible with native CLI and
//! WebAssembly (Spin / Wasmtime) targets.

pub mod image_prep;
pub mod model;
pub mod prompt;
pub mod selector;

pub use image_prep::{
    encode_dynamic_image_to_base64, preprocess_image_to_base64, PreprocessedImage,
    DEFAULT_MAX_DIMENSION,
};
pub use model::{
    HardwareProfile, OllamaGenerateRequest, OllamaGenerateResponse, OllamaModelInfo,
    OllamaTagsResponse, PhotoAnalysis, PhotoDescError,
};
pub use prompt::{build_analysis_prompt, build_ollama_generate_request, parse_photo_analysis_json};
pub use selector::{
    determine_memory_tier, is_vision_model, recommended_model_for_tier, select_best_vlm, MemoryTier,
};

#[cfg(test)]
mod tests {
    use super::*;
    use image::{DynamicImage, RgbImage};
    use std::io::Cursor;

    // photo-analysis-mvp AC-1: Typed PhotoAnalysis schema and prompt builder without OS dependencies
    #[test]
    fn test_photo_analysis_schema_and_prompt() {
        let prompt = build_analysis_prompt();
        assert!(prompt.contains("Personen"));
        assert!(prompt.contains("Tiere"));
        assert!(prompt.contains("Sehenswürdigkeiten"));
        assert!(prompt.contains("Architektur"));
        assert!(prompt.contains("Vegetation"));
        assert!(prompt.contains("Wetter"));
        assert!(prompt.contains("Tageszeit"));
        assert!(prompt.contains("sichtbare Texte"));
        assert!(prompt.contains("keywords"));

        let sample_json = r#"
        {
            "description": "Ein sonniger Platz vor dem Brandenburger Tor in Berlin.",
            "detected_people": ["Zwei Fußgänger im Vordergrund"],
            "detected_animals": ["Eine Taube auf dem Pflaster"],
            "location": "Berlin, Deutschland",
            "landmarks": ["Brandenburger Tor"],
            "architecture": "Klassizismus",
            "vegetation": ["Lindenbäume am Rand"],
            "weather": "Sonnig, leicht bewölkt",
            "time_of_day": "Nachmittag",
            "detected_text": ["Pariser Platz"],
            "keywords": ["berlin", "brandenburger tor", "architektur", "sommer"]
        }
        "#;

        let parsed = parse_photo_analysis_json(sample_json).expect("valid JSON should parse");
        assert_eq!(parsed.location.as_deref(), Some("Berlin, Deutschland"));
        assert_eq!(parsed.landmarks, vec!["Brandenburger Tor"]);
        assert_eq!(parsed.detected_animals, vec!["Eine Taube auf dem Pflaster"]);
        assert_eq!(parsed.detected_text, vec!["Pariser Platz"]);
        assert_eq!(parsed.keywords.len(), 4);

        // Verify resilient deserialization when a VLM returns arrays for string fields or strings for array fields.
        let vlm_variant_json = r#"
        {
            "description": ["Ein historisches Gebäude", "mit Turm."],
            "detected_people": "Keine Personen sichtbar",
            "detected_animals": [],
            "location": ["Altstadt", "Europa"],
            "landmarks": "Rathaus",
            "architecture": ["Gotik", "Backstein"],
            "vegetation": "Bäume im Hintergrund",
            "weather": ["Bewölkt", "Trocken"],
            "time_of_day": ["Nachmittag"],
            "detected_text": [{"text": "Eingang"}],
            "keywords": ["altstadt", "gotik"]
        }
        "#;
        let coerced =
            parse_photo_analysis_json(vlm_variant_json).expect("variant VLM JSON should coerce");
        assert_eq!(coerced.description, "Ein historisches Gebäude mit Turm.");
        assert_eq!(coerced.location.as_deref(), Some("Altstadt, Europa"));
        assert_eq!(coerced.architecture.as_deref(), Some("Gotik, Backstein"));
        assert_eq!(coerced.detected_people, vec!["Keine Personen sichtbar"]);
        assert_eq!(coerced.detected_text, vec!["Eingang"]);
    }

    // photo-analysis-mvp AC-2: Deterministic VLM filtering and memory-tier model selection
    #[test]
    fn test_vlm_selection_by_hardware_tiers() {
        let installed = vec![
            OllamaModelInfo {
                name: "llama3.1:8b".to_string(),
                size: 4_700_000_000,
                capabilities: vec![],
            },
            OllamaModelInfo {
                name: "mistral:latest".to_string(),
                size: 4_100_000_000,
                capabilities: vec![],
            },
            OllamaModelInfo {
                name: "moondream:latest".to_string(),
                size: 1_700_000_000,
                capabilities: vec!["vision".to_string()],
            },
            OllamaModelInfo {
                name: "llama3.2-vision:11b".to_string(),
                size: 7_900_000_000,
                capabilities: vec!["vision".to_string()],
            },
            OllamaModelInfo {
                name: "llama3.2-vision:90b".to_string(),
                size: 55_000_000_000,
                capabilities: vec!["vision".to_string()],
            },
        ];

        let compact_hw = HardwareProfile {
            cpu_brand: "Test CPU".to_string(),
            cpu_cores: 4,
            total_memory_gb: 8.0,
            available_memory_gb: 6.0,
            unified_memory: false,
        };
        let selected_compact =
            select_best_vlm(&compact_hw, &installed).expect("should select compact VLM");
        assert_eq!(selected_compact.name, "moondream:latest");

        let standard_hw = HardwareProfile {
            cpu_brand: "Apple M3 Pro".to_string(),
            cpu_cores: 12,
            total_memory_gb: 18.0,
            available_memory_gb: 14.0,
            unified_memory: true,
        };
        let selected_standard =
            select_best_vlm(&standard_hw, &installed).expect("should select standard VLM");
        assert_eq!(selected_standard.name, "llama3.2-vision:11b");

        let highend_hw = HardwareProfile {
            cpu_brand: "Apple M3 Max".to_string(),
            cpu_cores: 16,
            total_memory_gb: 64.0,
            available_memory_gb: 48.0,
            unified_memory: true,
        };
        let selected_highend =
            select_best_vlm(&highend_hw, &installed).expect("should select high-end VLM");
        assert_eq!(selected_highend.name, "llama3.2-vision:90b");
    }

    // photo-analysis-mvp AC-3: Downscale oversized images to max dimension and encode as Base64
    #[test]
    fn test_image_downscaling_and_base64() {
        let img = DynamicImage::ImageRgb8(RgbImage::new(2400, 1600));
        let mut raw_png = Cursor::new(Vec::new());
        img.write_to(&mut raw_png, image::ImageFormat::Png)
            .expect("encode synthetic PNG");

        let processed = preprocess_image_to_base64(&raw_png.into_inner(), 1200)
            .expect("preprocess image should succeed");

        assert_eq!(processed.original_width, 2400);
        assert_eq!(processed.original_height, 1600);
        assert_eq!(processed.resized_width, 1200);
        assert_eq!(processed.resized_height, 800);
        assert!(!processed.base64_jpeg.is_empty());
    }
}
