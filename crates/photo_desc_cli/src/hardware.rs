// SPDX-License-Identifier: Apache-2.0

//! Native hardware detection using `sysinfo` for CPU, RAM, and Unified Memory inspection.

use photo_desc_core::HardwareProfile;
use sysinfo::System;

const BYTES_PER_GB: f64 = 1_073_741_824.0;

/// Detects the current host hardware profile (CPU brand, core count, total/available memory,
/// and whether the system uses Apple Silicon unified memory).
pub fn detect_host_hardware() -> HardwareProfile {
    let mut sys = System::new_all();
    sys.refresh_all();

    let cpus = sys.cpus();
    let cpu_cores = cpus.len().max(1);
    let cpu_brand = cpus
        .first()
        .map(|c| c.brand().trim().to_string())
        .filter(|b| !b.is_empty())
        .unwrap_or_else(|| "Unknown CPU".to_string());

    let total_memory_gb = (sys.total_memory() as f64) / BYTES_PER_GB;
    let raw_available_gb = (sys.available_memory() as f64) / BYTES_PER_GB;

    let unified_memory = cfg!(target_os = "macos") && cfg!(target_arch = "aarch64");

    // On Unified Memory architectures (Apple Silicon), macOS dynamically frees file cache for
    // Metal/Ollama up to ~75% of total RAM even if `available_memory()` reports less free RAM.
    let available_memory_gb = if unified_memory {
        raw_available_gb.max(total_memory_gb * 0.75)
    } else if raw_available_gb > 0.0 {
        raw_available_gb
    } else {
        total_memory_gb * 0.70
    };

    HardwareProfile {
        cpu_brand,
        cpu_cores,
        total_memory_gb,
        available_memory_gb,
        unified_memory,
    }
}
