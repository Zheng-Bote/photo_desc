// SPDX-License-Identifier: Apache-2.0

//! Blocking HTTP client for communicating with a local Ollama instance.

use std::time::Duration;

use photo_desc_core::{
    build_ollama_generate_request, parse_photo_analysis_json, OllamaGenerateResponse,
    OllamaModelInfo, OllamaTagsResponse, PhotoAnalysis,
};
use reqwest::blocking::Client;
use thiserror::Error;

/// Errors returned by the native Ollama HTTP client.
#[derive(Debug, Error)]
pub enum CliClientError {
    /// Underlying HTTP transport error.
    #[error("HTTP request to Ollama failed: {0}")]
    Http(#[from] reqwest::Error),

    /// Core domain or JSON parsing error.
    #[error("core processing error: {0}")]
    Core(#[from] photo_desc_core::PhotoDescError),
}

/// Synchronous HTTP client wrapping the local Ollama API endpoints.
pub struct OllamaClient {
    base_url: String,
    http: Client,
}

impl OllamaClient {
    /// Creates a new [`OllamaClient`] targeting `base_url` (e.g. `http://127.0.0.1:11434`).
    pub fn new(base_url: impl Into<String>) -> Result<Self, CliClientError> {
        let http = Client::builder()
            .timeout(Duration::from_secs(300))
            .build()?;
        Ok(Self {
            base_url: base_url.into().trim_end_matches('/').to_string(),
            http,
        })
    }

    /// Queries `GET /api/tags` to retrieve all locally installed Ollama models.
    pub fn list_installed_models(&self) -> Result<Vec<OllamaModelInfo>, CliClientError> {
        let url = format!("{}/api/tags", self.base_url);
        let resp: OllamaTagsResponse = self.http.get(&url).send()?.error_for_status()?.json()?;
        Ok(resp.models)
    }

    /// Sends a preprocessed Base64 image to `POST /api/generate` using the selected VLM
    /// and parses the structured [`PhotoAnalysis`] JSON response.
    pub fn analyze_image(
        &self,
        model: &str,
        base64_image: String,
    ) -> Result<PhotoAnalysis, CliClientError> {
        let url = format!("{}/api/generate", self.base_url);
        let req_payload = build_ollama_generate_request(model, base64_image);
        let resp: OllamaGenerateResponse = self
            .http
            .post(&url)
            .json(&req_payload)
            .send()?
            .error_for_status()?
            .json()?;

        let analysis = parse_photo_analysis_json(&resp.response)?;
        Ok(analysis)
    }
}
