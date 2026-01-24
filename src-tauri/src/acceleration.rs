use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Backend {
    CoreML,
    Metal,
    Cuda,
    Cpu,
}

impl std::fmt::Display for Backend {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Backend::CoreML => write!(f, "Core ML (Neural Engine)"),
            Backend::Metal => write!(f, "Metal (GPU)"),
            Backend::Cuda => write!(f, "CUDA (NVIDIA GPU)"),
            Backend::Cpu => write!(f, "CPU"),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct AccelerationInfo {
    pub platform: String,
    pub is_apple_silicon: bool,
    pub macos_version: Option<(u32, u32)>,
    pub coreml_available: bool,
    pub metal_available: bool,
    pub cuda_available: bool,
    pub ram_gb: u64,
    pub recommended_backend: Backend,
    pub recommended_model: String,
}

/// Detect available acceleration backends for the current system
pub fn detect_acceleration() -> AccelerationInfo {
    let platform = std::env::consts::OS.to_string();
    let is_apple_silicon = detect_apple_silicon();
    let macos_version = get_macos_version();
    let ram_gb = get_system_ram_gb();

    // Determine available backends
    let coreml_available = cfg!(target_os = "macos") && is_apple_silicon &&
        macos_version.map(|(major, _)| major >= 12).unwrap_or(false);
    let metal_available = cfg!(target_os = "macos");
    let cuda_available = detect_cuda();

    // Determine recommended backend (priority order)
    let recommended_backend = if coreml_available {
        Backend::CoreML
    } else if metal_available {
        Backend::Metal
    } else if cuda_available {
        Backend::Cuda
    } else {
        Backend::Cpu
    };

    // Recommend model based on RAM
    let recommended_model = recommend_model_for_ram(ram_gb, recommended_backend);

    println!("[DEBUG] acceleration: Platform = {}", platform);
    println!("[DEBUG] acceleration: Apple Silicon = {}", is_apple_silicon);
    println!("[DEBUG] acceleration: macOS version = {:?}", macos_version);
    println!("[DEBUG] acceleration: RAM = {} GB", ram_gb);
    println!("[DEBUG] acceleration: Core ML available = {}", coreml_available);
    println!("[DEBUG] acceleration: Metal available = {}", metal_available);
    println!("[DEBUG] acceleration: CUDA available = {}", cuda_available);
    println!("[DEBUG] acceleration: Recommended backend = {:?}", recommended_backend);
    println!("[DEBUG] acceleration: Recommended model = {}", recommended_model);

    AccelerationInfo {
        platform,
        is_apple_silicon,
        macos_version,
        coreml_available,
        metal_available,
        cuda_available,
        ram_gb,
        recommended_backend,
        recommended_model,
    }
}

/// Get list of available backends in priority order
pub fn get_available_backends() -> Vec<Backend> {
    let info = detect_acceleration();
    let mut backends = Vec::new();

    if info.coreml_available {
        backends.push(Backend::CoreML);
    }
    if info.metal_available {
        backends.push(Backend::Metal);
    }
    if info.cuda_available {
        backends.push(Backend::Cuda);
    }
    backends.push(Backend::Cpu);

    backends
}

/// Detect if running on Apple Silicon
fn detect_apple_silicon() -> bool {
    #[cfg(target_os = "macos")]
    {
        // Check CPU architecture
        std::env::consts::ARCH == "aarch64"
    }
    #[cfg(not(target_os = "macos"))]
    {
        false
    }
}

/// Get macOS version as (major, minor)
fn get_macos_version() -> Option<(u32, u32)> {
    #[cfg(target_os = "macos")]
    {
        use std::process::Command;
        let output = Command::new("sw_vers")
            .arg("-productVersion")
            .output()
            .ok()?;
        let version_str = String::from_utf8_lossy(&output.stdout);
        let parts: Vec<&str> = version_str.trim().split('.').collect();
        if parts.len() >= 2 {
            let major = parts[0].parse().ok()?;
            let minor = parts[1].parse().ok()?;
            return Some((major, minor));
        }
        None
    }
    #[cfg(not(target_os = "macos"))]
    {
        None
    }
}

/// Get system RAM in gigabytes
fn get_system_ram_gb() -> u64 {
    #[cfg(target_os = "macos")]
    {
        use std::process::Command;
        if let Ok(output) = Command::new("sysctl")
            .arg("-n")
            .arg("hw.memsize")
            .output()
        {
            if let Ok(mem_str) = String::from_utf8(output.stdout) {
                if let Ok(bytes) = mem_str.trim().parse::<u64>() {
                    return bytes / (1024 * 1024 * 1024);
                }
            }
        }
        8 // Default fallback
    }
    #[cfg(target_os = "windows")]
    {
        // Use Windows API to get memory info
        use std::process::Command;
        if let Ok(output) = Command::new("wmic")
            .args(["computersystem", "get", "TotalPhysicalMemory"])
            .output()
        {
            if let Ok(mem_str) = String::from_utf8(output.stdout) {
                for line in mem_str.lines() {
                    if let Ok(bytes) = line.trim().parse::<u64>() {
                        return bytes / (1024 * 1024 * 1024);
                    }
                }
            }
        }
        8 // Default fallback
    }
    #[cfg(target_os = "linux")]
    {
        if let Ok(content) = std::fs::read_to_string("/proc/meminfo") {
            for line in content.lines() {
                if line.starts_with("MemTotal:") {
                    let parts: Vec<&str> = line.split_whitespace().collect();
                    if parts.len() >= 2 {
                        if let Ok(kb) = parts[1].parse::<u64>() {
                            return kb / (1024 * 1024);
                        }
                    }
                }
            }
        }
        8 // Default fallback
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        8 // Default fallback
    }
}

/// Detect if CUDA is available
fn detect_cuda() -> bool {
    #[cfg(any(target_os = "windows", target_os = "linux"))]
    {
        use std::process::Command;
        Command::new("nvidia-smi")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        false
    }
}

/// Recommend model based on available RAM and backend
fn recommend_model_for_ram(ram_gb: u64, backend: Backend) -> String {
    // Model memory requirements (approximate)
    // tiny: ~400MB, base: ~500MB, small: ~1GB, medium: ~3GB, large: ~6GB

    // With acceleration (Core ML/Metal/CUDA), we can be more aggressive
    let is_accelerated = matches!(backend, Backend::CoreML | Backend::Metal | Backend::Cuda);

    if is_accelerated {
        match ram_gb {
            0..=4 => "small".to_string(),
            5..=7 => "medium".to_string(),
            8..=15 => "medium".to_string(),
            _ => "large".to_string(),
        }
    } else {
        // CPU only - be more conservative
        match ram_gb {
            0..=4 => "tiny".to_string(),
            5..=7 => "base".to_string(),
            8..=15 => "small".to_string(),
            _ => "medium".to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_acceleration() {
        let info = detect_acceleration();
        assert!(!info.platform.is_empty());
        assert!(info.ram_gb > 0);
    }

    #[test]
    fn test_recommend_model() {
        assert_eq!(recommend_model_for_ram(4, Backend::Cpu), "tiny");
        assert_eq!(recommend_model_for_ram(8, Backend::Cpu), "small");
        assert_eq!(recommend_model_for_ram(8, Backend::CoreML), "medium");
        assert_eq!(recommend_model_for_ram(32, Backend::CoreML), "large");
    }

    #[test]
    fn test_backend_display() {
        assert_eq!(format!("{}", Backend::CoreML), "Core ML (Neural Engine)");
        assert_eq!(format!("{}", Backend::Metal), "Metal (GPU)");
        assert_eq!(format!("{}", Backend::Cuda), "CUDA (NVIDIA GPU)");
        assert_eq!(format!("{}", Backend::Cpu), "CPU");
    }

    #[test]
    fn test_backend_serialization() {
        // Test JSON serialization
        let backend = Backend::CoreML;
        let json = serde_json::to_string(&backend).unwrap();
        assert_eq!(json, "\"coreml\"");

        let backend = Backend::Metal;
        let json = serde_json::to_string(&backend).unwrap();
        assert_eq!(json, "\"metal\"");

        let backend = Backend::Cuda;
        let json = serde_json::to_string(&backend).unwrap();
        assert_eq!(json, "\"cuda\"");

        let backend = Backend::Cpu;
        let json = serde_json::to_string(&backend).unwrap();
        assert_eq!(json, "\"cpu\"");
    }

    #[test]
    fn test_backend_deserialization() {
        let backend: Backend = serde_json::from_str("\"coreml\"").unwrap();
        assert_eq!(backend, Backend::CoreML);

        let backend: Backend = serde_json::from_str("\"metal\"").unwrap();
        assert_eq!(backend, Backend::Metal);

        let backend: Backend = serde_json::from_str("\"cuda\"").unwrap();
        assert_eq!(backend, Backend::Cuda);

        let backend: Backend = serde_json::from_str("\"cpu\"").unwrap();
        assert_eq!(backend, Backend::Cpu);
    }

    #[test]
    fn test_acceleration_info_serialization() {
        let info = AccelerationInfo {
            platform: "macos".to_string(),
            is_apple_silicon: true,
            macos_version: Some((14, 0)),
            coreml_available: true,
            metal_available: true,
            cuda_available: false,
            ram_gb: 16,
            recommended_backend: Backend::CoreML,
            recommended_model: "medium".to_string(),
        };

        let json = serde_json::to_string(&info).unwrap();

        assert!(json.contains("\"platform\":\"macos\""));
        assert!(json.contains("\"is_apple_silicon\":true"));
        assert!(json.contains("\"coreml_available\":true"));
        assert!(json.contains("\"metal_available\":true"));
        assert!(json.contains("\"cuda_available\":false"));
        assert!(json.contains("\"ram_gb\":16"));
        assert!(json.contains("\"recommended_backend\":\"coreml\""));
        assert!(json.contains("\"recommended_model\":\"medium\""));
    }

    #[test]
    fn test_platform_detection() {
        let info = detect_acceleration();

        // Platform should match the compile target
        #[cfg(target_os = "macos")]
        assert_eq!(info.platform, "macos");

        #[cfg(target_os = "windows")]
        assert_eq!(info.platform, "windows");

        #[cfg(target_os = "linux")]
        assert_eq!(info.platform, "linux");
    }

    #[test]
    fn test_apple_silicon_detection() {
        let info = detect_acceleration();

        #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
        assert!(info.is_apple_silicon, "Should detect Apple Silicon on aarch64 Mac");

        #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
        assert!(!info.is_apple_silicon, "Should not detect Apple Silicon on Intel Mac");

        #[cfg(not(target_os = "macos"))]
        assert!(!info.is_apple_silicon, "Should not detect Apple Silicon on non-Mac");
    }

    #[test]
    fn test_macos_version_format() {
        let info = detect_acceleration();

        #[cfg(target_os = "macos")]
        {
            assert!(info.macos_version.is_some(), "macOS version should be detected");
            let (major, minor) = info.macos_version.unwrap();
            assert!(major >= 10, "macOS major version should be >= 10");
            assert!(minor < 100, "macOS minor version should be < 100");
        }

        #[cfg(not(target_os = "macos"))]
        assert!(info.macos_version.is_none(), "macOS version should be None on non-Mac");
    }

    #[test]
    fn test_coreml_availability_requirements() {
        let info = detect_acceleration();

        // Core ML requires: macOS + Apple Silicon + macOS 12+
        if info.coreml_available {
            assert_eq!(info.platform, "macos", "CoreML requires macOS");
            assert!(info.is_apple_silicon, "CoreML requires Apple Silicon");
            assert!(
                info.macos_version.map(|(major, _)| major >= 12).unwrap_or(false),
                "CoreML requires macOS 12+"
            );
        }
    }

    #[test]
    fn test_metal_availability() {
        let info = detect_acceleration();

        #[cfg(target_os = "macos")]
        assert!(info.metal_available, "Metal should be available on macOS");

        #[cfg(not(target_os = "macos"))]
        assert!(!info.metal_available, "Metal should not be available on non-Mac");
    }

    #[test]
    fn test_recommended_backend_priority() {
        // Verify the backend priority logic
        let info = detect_acceleration();

        if info.coreml_available {
            assert_eq!(info.recommended_backend, Backend::CoreML, "CoreML should be preferred when available");
        } else if info.metal_available {
            assert_eq!(info.recommended_backend, Backend::Metal, "Metal should be preferred when CoreML unavailable");
        } else if info.cuda_available {
            assert_eq!(info.recommended_backend, Backend::Cuda, "CUDA should be preferred when Metal unavailable");
        } else {
            assert_eq!(info.recommended_backend, Backend::Cpu, "CPU should be fallback");
        }
    }

    #[test]
    fn test_ram_detection() {
        let info = detect_acceleration();
        assert!(info.ram_gb >= 1, "RAM should be at least 1GB");
        assert!(info.ram_gb <= 1024, "RAM should be reasonable (< 1TB)");
    }

    #[test]
    fn test_model_recommendation_cpu() {
        // CPU recommendations should be more conservative
        assert_eq!(recommend_model_for_ram(2, Backend::Cpu), "tiny");
        assert_eq!(recommend_model_for_ram(4, Backend::Cpu), "tiny");
        assert_eq!(recommend_model_for_ram(6, Backend::Cpu), "base");
        assert_eq!(recommend_model_for_ram(8, Backend::Cpu), "small");
        assert_eq!(recommend_model_for_ram(16, Backend::Cpu), "medium");
        assert_eq!(recommend_model_for_ram(32, Backend::Cpu), "medium");
    }

    #[test]
    fn test_model_recommendation_accelerated() {
        // Accelerated backends can use larger models
        for backend in [Backend::CoreML, Backend::Metal, Backend::Cuda] {
            assert_eq!(recommend_model_for_ram(4, backend), "small");
            assert_eq!(recommend_model_for_ram(8, backend), "medium");
            assert_eq!(recommend_model_for_ram(16, backend), "large");
            assert_eq!(recommend_model_for_ram(32, backend), "large");
        }
    }

    #[test]
    fn test_recommended_model_valid() {
        let info = detect_acceleration();

        let valid_models = ["tiny", "base", "small", "medium", "large"];
        assert!(
            valid_models.contains(&info.recommended_model.as_str()),
            "Recommended model '{}' should be a valid model name",
            info.recommended_model
        );
    }

    #[test]
    fn test_backend_equality() {
        assert_eq!(Backend::CoreML, Backend::CoreML);
        assert_eq!(Backend::Metal, Backend::Metal);
        assert_eq!(Backend::Cuda, Backend::Cuda);
        assert_eq!(Backend::Cpu, Backend::Cpu);

        assert_ne!(Backend::CoreML, Backend::Metal);
        assert_ne!(Backend::Metal, Backend::Cuda);
        assert_ne!(Backend::Cuda, Backend::Cpu);
    }

    #[test]
    fn test_backend_clone() {
        let backend = Backend::CoreML;
        let cloned = backend.clone();
        assert_eq!(backend, cloned);
    }

    #[test]
    fn test_acceleration_info_clone() {
        let info = detect_acceleration();
        let cloned = info.clone();

        assert_eq!(info.platform, cloned.platform);
        assert_eq!(info.is_apple_silicon, cloned.is_apple_silicon);
        assert_eq!(info.coreml_available, cloned.coreml_available);
        assert_eq!(info.ram_gb, cloned.ram_gb);
        assert_eq!(info.recommended_backend, cloned.recommended_backend);
    }

    #[test]
    fn test_backend_copy() {
        let backend = Backend::Metal;
        let copied: Backend = backend; // Copy
        assert_eq!(backend, copied); // Original still valid (Copy trait)
    }
}
