// SPDX-License-Identifier: Apache-2.0

//! Deterministic vision-language model (VLM) filtering and hardware-aware model selection.

use crate::model::{HardwareProfile, OllamaModelInfo, PhotoDescError};

/// Known vision-capable model family substrings in Ollama.
const VISION_MODEL_PATTERNS: &[&str] = &[
    "vision",
    "llava",
    "bakllava",
    "moondream",
    "minicpm-v",
    "qwen2-vl",
    "qwen2vl",
    "qwen2.5-vl",
    "qwen2.5vl",
    "qwen3-vl",
    "qwen3vl",
    "pixtral",
    "gemma3",
    "gemma4",
];

/// Hardware memory tier used for selecting the most capable VLM that fits into RAM/VRAM.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryTier {
    /// Lightweight tier (< 8 GB available memory): prefers compact models like `moondream` or `llava:7b`.
    Compact,
    /// Mid-range tier (8 GB to 32 GB): prefers `llama3.2-vision:11b`, `qwen2.5-vl:7b`, `qwen2-vl:7b`, `minicpm-v`.
    Standard,
    /// High-end tier (> 32 GB): prefers `llama3.2-vision:90b`, `qwen2.5-vl:72b`, `qwen2-vl:72b`, with fallback to Standard/Compact.
    HighEnd,
}

/// Determines the [`MemoryTier`] from the provided [`HardwareProfile`].
pub fn determine_memory_tier(hardware: &HardwareProfile) -> MemoryTier {
    let mem = hardware.effective_vlm_memory_gb();
    if mem < 8.0 {
        MemoryTier::Compact
    } else if mem <= 32.0 {
        MemoryTier::Standard
    } else {
        MemoryTier::HighEnd
    }
}

/// Returns `true` if the model name corresponds to a known multimodal vision-language model (VLM).
pub fn is_vision_model(model_name: &str) -> bool {
    let lower = model_name.to_ascii_lowercase();
    VISION_MODEL_PATTERNS
        .iter()
        .any(|pattern| lower.contains(pattern))
}

/// Recommended `ollama pull` model name for a given [`MemoryTier`] when no VLM is installed.
pub fn recommended_model_for_tier(tier: MemoryTier) -> &'static str {
    match tier {
        MemoryTier::Compact => "moondream:latest",
        MemoryTier::Standard => "llama3.2-vision:11b",
        MemoryTier::HighEnd => "llama3.2-vision:90b",
    }
}

/// Returns `true` if the model metadata indicates vision capabilities (either via Ollama's
/// `capabilities` list or via known multimodal model name patterns).
pub fn is_vision_capable_model(model: &OllamaModelInfo) -> bool {
    if model
        .capabilities
        .iter()
        .any(|c| c.eq_ignore_ascii_case("vision"))
    {
        return true;
    }
    is_vision_model(&model.name)
}

/// Assigns a preference score to a vision model for a given [`MemoryTier`].
/// Returns `None` if the model exceeds the memory capacity of the tier.
fn score_model_for_tier(model_name: &str, tier: MemoryTier) -> Option<u32> {
    let lower = model_name.to_ascii_lowercase();
    let is_large = lower.contains(":90b") || lower.contains(":72b") || lower.contains(":34b");
    let is_qwen_vl = lower.contains("qwen2.5-vl")
        || lower.contains("qwen2.5vl")
        || lower.contains("qwen2-vl")
        || lower.contains("qwen2vl");
    let is_medium = lower.contains(":11b")
        || lower.contains(":12b")
        || lower.contains(":13b")
        || lower.contains(":7b")
        || lower.contains(":8b")
        || lower.contains("minicpm-v")
        || (lower.contains("llama3.2-vision") && !is_large)
        || (is_qwen_vl && !is_large);

    match tier {
        MemoryTier::Compact => {
            if is_large {
                None
            } else if lower.contains("moondream") {
                Some(100)
            } else if lower.contains("minicpm-v") {
                Some(85)
            } else if is_qwen_vl || lower.contains(":7b") || lower.contains("llava") {
                Some(75)
            } else {
                Some(50)
            }
        }
        MemoryTier::Standard => {
            if is_large {
                None
            } else if lower.contains("llama3.2-vision") {
                Some(100)
            } else if is_qwen_vl {
                Some(96)
            } else if lower.contains("gemma4") || lower.contains("gemma3") {
                Some(92)
            } else if lower.contains("minicpm-v") {
                Some(90)
            } else if lower.contains("llava") && is_medium {
                Some(80)
            } else if lower.contains("moondream") {
                Some(60)
            } else {
                Some(70)
            }
        }
        MemoryTier::HighEnd => {
            if lower.contains("llama3.2-vision:90b") {
                Some(100)
            } else if is_qwen_vl && is_large {
                Some(98)
            } else if is_large {
                Some(92)
            } else if lower.contains("llama3.2-vision") {
                Some(88)
            } else if is_qwen_vl {
                Some(85)
            } else if lower.contains("gemma4") || lower.contains("gemma3") {
                Some(82)
            } else if lower.contains("minicpm-v") {
                Some(75)
            } else if lower.contains("llava") {
                Some(70)
            } else {
                Some(50)
            }
        }
    }
}

/// Filters installed Ollama models to vision-capable models and selects the optimal VLM
/// for the given [`HardwareProfile`].
pub fn select_best_vlm(
    hardware: &HardwareProfile,
    installed_models: &[OllamaModelInfo],
) -> Result<OllamaModelInfo, PhotoDescError> {
    let tier = determine_memory_tier(hardware);

    let vision_models: Vec<&OllamaModelInfo> = installed_models
        .iter()
        .filter(|m| is_vision_capable_model(m))
        .collect();

    if vision_models.is_empty() {
        return Err(PhotoDescError::NoVisionModelFound {
            recommended_pull: recommended_model_for_tier(tier).to_string(),
        });
    }

    let mut best_candidate: Option<(&OllamaModelInfo, u32)> = None;
    for model in &vision_models {
        if let Some(score) = score_model_for_tier(&model.name, tier) {
            match best_candidate {
                Some((_, best_score)) if score <= best_score => {}
                _ => best_candidate = Some((*model, score)),
            }
        }
    }

    if let Some((chosen, _)) = best_candidate {
        return Ok(chosen.clone());
    }

    // Fallback: if only oversized vision models are installed, return the smallest vision model.
    let fallback = vision_models
        .into_iter()
        .min_by_key(|m| if m.size > 0 { m.size } else { u64::MAX })
        .expect("vision_models is non-empty");
    Ok(fallback.clone())
}
