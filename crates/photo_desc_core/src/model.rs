// SPDX-License-Identifier: Apache-2.0

//! Core data models and error types for photo description and Ollama VLM interaction.

use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;
use thiserror::Error;

/// Domain error types for `photo_desc_core`.
#[derive(Debug, Error)]
pub enum PhotoDescError {
    /// Failed to decode or process the input image.
    #[error("image processing failed: {0}")]
    ImageProcessing(String),

    /// No suitable vision-language model (VLM) was found in the local Ollama list.
    #[error("no suitable vision model found among installed Ollama models (recommended pull: {recommended_pull})")]
    NoVisionModelFound {
        /// Suggested `ollama pull <model>` command for the detected hardware tier.
        recommended_pull: String,
    },

    /// Failed to serialize or deserialize JSON payloads.
    #[error("json parsing error: {0}")]
    JsonError(#[from] serde_json::Error),
}

/// Converts an arbitrary [`serde_json::Value`] into a flat list of non-empty strings.
fn value_to_string_list(val: &Value) -> Vec<String> {
    match val {
        Value::Null => Vec::new(),
        Value::String(s) => {
            let trimmed = s.trim();
            if trimmed.is_empty() {
                Vec::new()
            } else {
                vec![trimmed.to_string()]
            }
        }
        Value::Bool(b) => vec![b.to_string()],
        Value::Number(n) => vec![n.to_string()],
        Value::Array(arr) => arr.iter().flat_map(value_to_string_list).collect(),
        Value::Object(map) => {
            let mut items = Vec::new();
            for (k, v) in map {
                let sub = value_to_string_list(v);
                if !sub.is_empty() {
                    if map.len() == 1 {
                        items.extend(sub);
                    } else {
                        items.push(format!("{k}: {}", sub.join(", ")));
                    }
                }
            }
            items
        }
    }
}

/// Resilient deserializer for required string fields (accepts string, array of strings, or object).
fn deserialize_flexible_string<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: Deserializer<'de>,
{
    let val = Value::deserialize(deserializer)?;
    Ok(value_to_string_list(&val).join(" "))
}

/// Resilient deserializer for optional string fields (accepts string, array of strings, object, or null).
fn deserialize_flexible_opt_string<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: Deserializer<'de>,
{
    let val = Value::deserialize(deserializer)?;
    let list = value_to_string_list(&val);
    if list.is_empty() {
        Ok(None)
    } else {
        Ok(Some(list.join(", ")))
    }
}

/// Resilient deserializer for string list fields (accepts array of strings/objects, single string, or null).
fn deserialize_flexible_vec_string<'de, D>(deserializer: D) -> Result<Vec<String>, D::Error>
where
    D: Deserializer<'de>,
{
    let val = Value::deserialize(deserializer)?;
    Ok(value_to_string_list(&val))
}

/// Structured photo analysis output matching all required visual categories and keywords.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhotoAnalysis {
    /// Detailed description of the entire photo scene.
    #[serde(default, deserialize_with = "deserialize_flexible_string")]
    pub description: String,

    /// Detected persons, their appearance, or activities.
    #[serde(default, deserialize_with = "deserialize_flexible_vec_string")]
    pub detected_people: Vec<String>,

    /// Detected animals and their activities.
    #[serde(default, deserialize_with = "deserialize_flexible_vec_string")]
    pub detected_animals: Vec<String>,

    /// Estimated or recognizable location / environment type.
    #[serde(default, deserialize_with = "deserialize_flexible_opt_string")]
    pub location: Option<String>,

    /// Recognizable sights, monuments, or landmarks.
    #[serde(default, deserialize_with = "deserialize_flexible_vec_string")]
    pub landmarks: Vec<String>,

    /// Architectural style and building characteristics.
    #[serde(default, deserialize_with = "deserialize_flexible_opt_string")]
    pub architecture: Option<String>,

    /// Recognizable vegetation, plants, and flora.
    #[serde(default, deserialize_with = "deserialize_flexible_vec_string")]
    pub vegetation: Vec<String>,

    /// Weather conditions visible in the photo.
    #[serde(default, deserialize_with = "deserialize_flexible_opt_string")]
    pub weather: Option<String>,

    /// Time of day or lighting condition.
    #[serde(default, deserialize_with = "deserialize_flexible_opt_string")]
    pub time_of_day: Option<String>,

    /// Visible texts, signs, or inscriptions (OCR).
    #[serde(default, deserialize_with = "deserialize_flexible_vec_string")]
    pub detected_text: Vec<String>,

    /// Structured keywords for indexing and cataloging.
    #[serde(default, deserialize_with = "deserialize_flexible_vec_string")]
    pub keywords: Vec<String>,
}

/// Hardware capabilities summary passed into the model selector.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HardwareProfile {
    /// CPU brand or model identifier.
    pub cpu_brand: String,
    /// Number of logical CPU cores.
    pub cpu_cores: usize,
    /// Total system memory in gigabytes (GB).
    pub total_memory_gb: f64,
    /// Available memory in gigabytes (GB) that can be allocated to VLM inference.
    pub available_memory_gb: f64,
    /// Indicates whether the platform uses unified memory (e.g., Apple Silicon).
    pub unified_memory: bool,
}

impl HardwareProfile {
    /// Returns the effective memory budget in GB usable for VLM inference.
    pub fn effective_vlm_memory_gb(&self) -> f64 {
        if self.available_memory_gb > 0.0 {
            self.available_memory_gb
        } else {
            self.total_memory_gb
        }
    }
}

/// Metadata entry for a single model returned by Ollama `GET /api/tags`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OllamaModelInfo {
    /// Model tag name, e.g. `llama3.2-vision:11b`, `qwen2.5vl:7b`, or `moondream:latest`.
    pub name: String,
    /// Size of the model on disk in bytes.
    #[serde(default)]
    pub size: u64,
    /// Optional capabilities reported by Ollama (e.g. `["completion", "vision"]`).
    #[serde(default)]
    pub capabilities: Vec<String>,
}

/// Response payload from Ollama `GET /api/tags`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OllamaTagsResponse {
    /// List of locally available models in Ollama.
    #[serde(default)]
    pub models: Vec<OllamaModelInfo>,
}

/// Request payload for Ollama `POST /api/generate`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OllamaGenerateRequest {
    /// Selected VLM model tag.
    pub model: String,
    /// Structured analysis prompt.
    pub prompt: String,
    /// Base64-encoded image payloads.
    pub images: Vec<String>,
    /// Enforce JSON format output (`"json"`).
    pub format: String,
    /// Disable streaming so a single complete JSON response is returned.
    pub stream: bool,
}

/// Response payload from Ollama `POST /api/generate` (`stream: false`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OllamaGenerateResponse {
    /// Model name that generated the response.
    pub model: String,
    /// Raw JSON string generated by the VLM.
    pub response: String,
    /// Indicates completion of generation.
    #[serde(default)]
    pub done: bool,
}
