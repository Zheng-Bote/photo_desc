// SPDX-License-Identifier: Apache-2.0

//! Command-line entrypoint for `photo_desc_cli`.

mod hardware;
mod ollama_client;

use std::fs;
use std::path::PathBuf;

use clap::Parser;
use hardware::detect_host_hardware;
use ollama_client::OllamaClient;
use photo_desc_core::{
    preprocess_image_to_base64, select_best_vlm, HardwareProfile, OllamaModelInfo, PhotoAnalysis,
    DEFAULT_MAX_DIMENSION,
};
use serde::Serialize;

/// Command-line arguments for local Ollama VLM photo analysis.
#[derive(Debug, Parser)]
#[command(
    name = "photo_desc",
    version,
    about = "Hardware-aware local photo description and structured JSON keyword extraction via Ollama VLMs"
)]
struct CliArgs {
    /// Path to the photo file to analyze (optional when `--inspect-only` is set).
    #[arg(short, long)]
    image: Option<PathBuf>,

    /// Base URL of the local Ollama server.
    #[arg(long, default_value = "http://127.0.0.1:11434")]
    ollama_url: String,

    /// Maximum edge length in pixels before Base64 encoding.
    #[arg(long, default_value_t = DEFAULT_MAX_DIMENSION)]
    max_dimension: u32,

    /// Explicit VLM model override (skips automatic model selection).
    #[arg(short, long)]
    model: Option<String>,

    /// Only inspect local hardware and select the optimal VLM from Ollama without analyzing an image.
    #[arg(long, default_value_t = false)]
    inspect_only: bool,
}

/// Complete CLI report combining hardware diagnostics, selected VLM, and photo analysis result.
#[derive(Debug, Serialize)]
pub struct CliExecutionReport {
    /// Detected host hardware parameters.
    pub hardware: HardwareProfile,
    /// Selected Ollama VLM tag name.
    pub selected_model: String,
    /// Structured photo analysis result (if an image was provided).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub analysis: Option<PhotoAnalysis>,
}

/// Orchestrates model resolution given a detected [`HardwareProfile`], optional user override,
/// and the list of locally installed Ollama models.
pub fn resolve_model_for_cli(
    hardware: &HardwareProfile,
    override_model: Option<&str>,
    installed_models: &[OllamaModelInfo],
) -> Result<String, photo_desc_core::PhotoDescError> {
    if let Some(explicit) = override_model {
        return Ok(explicit.to_string());
    }
    let chosen = select_best_vlm(hardware, installed_models)?;
    Ok(chosen.name)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = CliArgs::parse();
    let hardware = detect_host_hardware();
    let client = OllamaClient::new(&args.ollama_url)?;

    let installed_models = if args.model.is_some() {
        Vec::new()
    } else {
        client.list_installed_models()?
    };

    let selected_model =
        resolve_model_for_cli(&hardware, args.model.as_deref(), &installed_models)?;

    if args.inspect_only {
        let report = CliExecutionReport {
            hardware,
            selected_model,
            analysis: None,
        };
        println!("{}", serde_json::to_string_pretty(&report)?);
        return Ok(());
    }

    let image_path = args
        .image
        .ok_or("missing required --image <PATH> argument (or pass --inspect-only)")?;
    let raw_bytes = fs::read(&image_path)?;
    let preprocessed = preprocess_image_to_base64(&raw_bytes, args.max_dimension)?;

    let analysis = client.analyze_image(&selected_model, preprocessed.base64_jpeg)?;
    let report = CliExecutionReport {
        hardware,
        selected_model,
        analysis: Some(analysis),
    };

    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use photo_desc_core::parse_photo_analysis_json;

    // photo-analysis-mvp AC-4: Detect local hardware via sysinfo, select best VLM, and produce structured JSON output
    #[test]
    fn test_cli_hardware_detection_and_pipeline() {
        let hw = detect_host_hardware();
        assert!(hw.cpu_cores >= 1);
        assert!(hw.total_memory_gb > 0.0);
        assert!(hw.effective_vlm_memory_gb() > 0.0);

        let installed = vec![
            OllamaModelInfo {
                name: "qwen2.5-coder:7b".to_string(),
                size: 4_500_000_000,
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
        ];

        let model_name = resolve_model_for_cli(&hw, None, &installed)
            .expect("should resolve VLM for detected host hardware");
        assert!(
            model_name == "llama3.2-vision:11b" || model_name == "moondream:latest",
            "unexpected model selected: {model_name}"
        );

        let raw_ollama_json = r#"{
            "description": "Berglandschaft bei Sonnenaufgang.",
            "detected_people": [],
            "detected_animals": ["Adler am Himmel"],
            "location": "Alpen",
            "landmarks": ["Matterhorn"],
            "architecture": null,
            "vegetation": ["Kiefern", "Almwiese"],
            "weather": "Klar",
            "time_of_day": "Morgen",
            "detected_text": [],
            "keywords": ["alpen", "berge", "natur", "sonnenaufgang"]
        }"#;

        let analysis = parse_photo_analysis_json(raw_ollama_json).expect("parse analysis JSON");
        let report = CliExecutionReport {
            hardware: hw,
            selected_model: model_name,
            analysis: Some(analysis),
        };

        let serialized = serde_json::to_string_pretty(&report).expect("serialize CLI report");
        assert!(serialized.contains("\"selected_model\""));
        assert!(serialized.contains("\"Matterhorn\""));
        assert!(serialized.contains("\"keywords\""));
    }
}
