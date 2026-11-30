// SPDX-License-Identifier: Apache-2.0

//! Pure-Rust image downscaling and Base64 encoding prior to Ollama VLM inference.

use std::io::Cursor;

use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
use base64::Engine;
use image::imageops::FilterType;
use image::{DynamicImage, GenericImageView, ImageFormat};

use crate::model::PhotoDescError;

/// Default maximum edge length in pixels for preprocessed photos.
pub const DEFAULT_MAX_DIMENSION: u32 = 1280;

/// Metadata about the preprocessed image.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreprocessedImage {
    /// Original width in pixels.
    pub original_width: u32,
    /// Original height in pixels.
    pub original_height: u32,
    /// Width after downscaling in pixels.
    pub resized_width: u32,
    /// Height after downscaling in pixels.
    pub resized_height: u32,
    /// Base64-encoded JPEG payload ready for Ollama.
    pub base64_jpeg: String,
}

/// Decodes raw image bytes (JPEG, PNG, WebP), downscales the image if either dimension
/// exceeds `max_dimension` while preserving aspect ratio, encodes as JPEG, and returns
/// the Base64 string along with dimension metadata.
pub fn preprocess_image_to_base64(
    raw_bytes: &[u8],
    max_dimension: u32,
) -> Result<PreprocessedImage, PhotoDescError> {
    let effective_max = if max_dimension == 0 {
        DEFAULT_MAX_DIMENSION
    } else {
        max_dimension
    };

    let img = image::load_from_memory(raw_bytes)
        .map_err(|e| PhotoDescError::ImageProcessing(e.to_string()))?;

    encode_dynamic_image_to_base64(&img, effective_max)
}

/// Resizes an existing [`DynamicImage`] if larger than `max_dimension` and encodes it as Base64 JPEG.
pub fn encode_dynamic_image_to_base64(
    img: &DynamicImage,
    max_dimension: u32,
) -> Result<PreprocessedImage, PhotoDescError> {
    let (original_width, original_height) = img.dimensions();
    let resized = if original_width > max_dimension || original_height > max_dimension {
        img.resize(max_dimension, max_dimension, FilterType::Lanczos3)
    } else {
        img.clone()
    };

    let (resized_width, resized_height) = resized.dimensions();
    let rgb_image = resized.to_rgb8();

    let mut buffer = Cursor::new(Vec::new());
    DynamicImage::ImageRgb8(rgb_image)
        .write_to(&mut buffer, ImageFormat::Jpeg)
        .map_err(|e| PhotoDescError::ImageProcessing(e.to_string()))?;

    let base64_jpeg = BASE64_STANDARD.encode(buffer.into_inner());

    Ok(PreprocessedImage {
        original_width,
        original_height,
        resized_width,
        resized_height,
        base64_jpeg,
    })
}
