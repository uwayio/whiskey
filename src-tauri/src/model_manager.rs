use anyhow::{anyhow, Result};
use std::path::PathBuf;
use futures::StreamExt;
use std::io::Write;

/// Model download URLs
const GGML_BASE_URL: &str = "https://huggingface.co/ggerganov/whisper.cpp/resolve/main";

/// Core ML model URLs (encoder only - whisper.cpp uses these with GGML decoder)
const COREML_BASE_URL: &str = "https://huggingface.co/ggerganov/whisper.cpp/resolve/main";

/// Available model sizes with their GGML file names
pub const MODELS: &[(&str, &str, u64)] = &[
    ("tiny", "ggml-tiny.bin", 75),        // 75 MB
    ("base", "ggml-base.bin", 142),       // 142 MB
    ("small", "ggml-small.bin", 466),     // 466 MB
    ("medium", "ggml-medium.bin", 1500),  // 1.5 GB
    ("large", "ggml-large-v3.bin", 3000), // 3 GB
];

/// Core ML model file names (encoder models)
const COREML_MODELS: &[(&str, &str, u64)] = &[
    ("tiny", "ggml-tiny-encoder.mlmodelc.zip", 50),
    ("base", "ggml-base-encoder.mlmodelc.zip", 100),
    ("small", "ggml-small-encoder.mlmodelc.zip", 300),
    ("medium", "ggml-medium-encoder.mlmodelc.zip", 568),
    ("large", "ggml-large-v3-encoder.mlmodelc.zip", 1180),
];

#[derive(Clone, Debug, serde::Serialize)]
pub struct ModelInfo {
    pub name: String,
    pub ggml_path: Option<String>,
    pub coreml_path: Option<String>,
    pub ggml_size_mb: u64,
    pub coreml_size_mb: u64,
    pub is_downloaded: bool,
    pub has_coreml: bool,
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct DownloadProgress {
    pub model: String,
    pub file_type: String, // "ggml" or "coreml"
    pub progress: u32,
    pub downloaded_mb: u64,
    pub total_mb: u64,
}

/// Get the models directory
pub fn get_models_dir(app: &tauri::AppHandle) -> Result<PathBuf> {
    use tauri::Manager;
    let data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| anyhow!("Failed to get app data dir: {}", e))?;
    Ok(data_dir.join("models"))
}

/// List all models with their download status
pub fn list_models(models_dir: &PathBuf) -> Vec<ModelInfo> {
    MODELS.iter().map(|(name, ggml_file, ggml_size)| {
        let ggml_path = models_dir.join(ggml_file);
        let coreml_dir = models_dir.join(format!("ggml-{}-encoder.mlmodelc", name));

        let coreml_size = COREML_MODELS.iter()
            .find(|(n, _, _)| n == name)
            .map(|(_, _, size)| *size)
            .unwrap_or(0);

        ModelInfo {
            name: name.to_string(),
            ggml_path: if ggml_path.exists() { Some(ggml_path.to_string_lossy().to_string()) } else { None },
            coreml_path: if coreml_dir.exists() { Some(coreml_dir.to_string_lossy().to_string()) } else { None },
            ggml_size_mb: *ggml_size,
            coreml_size_mb: coreml_size,
            is_downloaded: ggml_path.exists(),
            has_coreml: coreml_dir.exists(),
        }
    }).collect()
}

/// Get GGML model path if it exists
pub fn get_ggml_path(models_dir: &PathBuf, model: &str) -> Option<PathBuf> {
    let ggml_file = MODELS.iter()
        .find(|(name, _, _)| *name == model)
        .map(|(_, file, _)| *file)?;

    let path = models_dir.join(ggml_file);
    if path.exists() { Some(path) } else { None }
}

/// Get Core ML model path if it exists
pub fn get_coreml_path(models_dir: &PathBuf, model: &str) -> Option<PathBuf> {
    let coreml_dir = models_dir.join(format!("ggml-{}-encoder.mlmodelc", model));
    if coreml_dir.exists() { Some(coreml_dir) } else { None }
}

/// Download GGML model file
pub async fn download_ggml_model<F>(
    models_dir: &PathBuf,
    model: &str,
    progress_callback: F,
) -> Result<PathBuf>
where
    F: Fn(DownloadProgress) + Send + 'static,
{
    let (_, ggml_file, expected_size) = MODELS.iter()
        .find(|(name, _, _)| *name == model)
        .ok_or_else(|| anyhow!("Unknown model: {}", model))?;

    let url = format!("{}/{}", GGML_BASE_URL, ggml_file);
    let output_path = models_dir.join(ggml_file);

    // Check if already downloaded
    if output_path.exists() {
        println!("[DEBUG] model_manager: GGML model already exists: {:?}", output_path);
        return Ok(output_path);
    }

    std::fs::create_dir_all(models_dir)?;

    println!("[DEBUG] model_manager: Downloading GGML model from {}", url);
    download_file(&url, &output_path, model, "ggml", *expected_size, progress_callback).await?;

    Ok(output_path)
}

/// Download Core ML model (zip file) and extract it
pub async fn download_coreml_model<F>(
    models_dir: &PathBuf,
    model: &str,
    progress_callback: F,
) -> Result<PathBuf>
where
    F: Fn(DownloadProgress) + Send + 'static,
{
    let (_, coreml_file, expected_size) = COREML_MODELS.iter()
        .find(|(name, _, _)| *name == model)
        .ok_or_else(|| anyhow!("Unknown model for Core ML: {}", model))?;

    let coreml_dir_name = format!("ggml-{}-encoder.mlmodelc", model);
    let output_dir = models_dir.join(&coreml_dir_name);

    // Check if already extracted
    if output_dir.exists() {
        println!("[DEBUG] model_manager: Core ML model already exists: {:?}", output_dir);
        return Ok(output_dir);
    }

    std::fs::create_dir_all(models_dir)?;

    let url = format!("{}/{}", COREML_BASE_URL, coreml_file);
    let zip_path = models_dir.join(coreml_file);

    println!("[DEBUG] model_manager: Downloading Core ML model from {}", url);
    download_file(&url, &zip_path, model, "coreml", *expected_size, progress_callback).await?;

    // Extract zip file
    println!("[DEBUG] model_manager: Extracting Core ML model...");
    extract_zip(&zip_path, models_dir)?;

    // Remove zip file after extraction
    let _ = std::fs::remove_file(&zip_path);

    Ok(output_dir)
}

/// Download both GGML and Core ML models
pub async fn download_model_with_coreml<F>(
    models_dir: &PathBuf,
    model: &str,
    progress_callback: F,
) -> Result<(PathBuf, Option<PathBuf>)>
where
    F: Fn(DownloadProgress) + Send + Clone + 'static,
{
    // Download GGML model first
    let ggml_path = download_ggml_model(models_dir, model, progress_callback.clone()).await?;

    // Then download Core ML model
    let coreml_path = match download_coreml_model(models_dir, model, progress_callback).await {
        Ok(path) => Some(path),
        Err(e) => {
            println!("[WARN] model_manager: Failed to download Core ML model: {}", e);
            None
        }
    };

    Ok((ggml_path, coreml_path))
}

/// Delete a model and its Core ML files
pub fn delete_model(models_dir: &PathBuf, model: &str) -> Result<()> {
    // Delete GGML file
    if let Some((_, ggml_file, _)) = MODELS.iter().find(|(name, _, _)| *name == model) {
        let ggml_path = models_dir.join(ggml_file);
        if ggml_path.exists() {
            std::fs::remove_file(&ggml_path)?;
            println!("[DEBUG] model_manager: Deleted GGML file: {:?}", ggml_path);
        }
    }

    // Delete Core ML directory
    let coreml_dir = models_dir.join(format!("ggml-{}-encoder.mlmodelc", model));
    if coreml_dir.exists() {
        std::fs::remove_dir_all(&coreml_dir)?;
        println!("[DEBUG] model_manager: Deleted Core ML directory: {:?}", coreml_dir);
    }

    Ok(())
}

/// Check available disk space
pub fn check_disk_space(path: &PathBuf, required_mb: u64) -> Result<bool> {
    #[cfg(target_os = "macos")]
    {
        use std::process::Command;
        let output = Command::new("df")
            .arg("-m")
            .arg(path)
            .output()?;

        let output_str = String::from_utf8_lossy(&output.stdout);
        for line in output_str.lines().skip(1) {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 4 {
                if let Ok(available) = parts[3].parse::<u64>() {
                    return Ok(available >= required_mb);
                }
            }
        }
        Ok(true) // Default to true if we can't determine
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (path, required_mb);
        Ok(true) // Skip check on other platforms for now
    }
}

/// Download a file with progress reporting
async fn download_file<F>(
    url: &str,
    output_path: &PathBuf,
    model: &str,
    file_type: &str,
    expected_size_mb: u64,
    progress_callback: F,
) -> Result<()>
where
    F: Fn(DownloadProgress) + Send + 'static,
{
    let client = reqwest::Client::new();
    let response = client.get(url).send().await?;

    if !response.status().is_success() {
        return Err(anyhow!("Failed to download: HTTP {}", response.status()));
    }

    let total_size = response.content_length().unwrap_or(expected_size_mb * 1024 * 1024);
    let total_mb = total_size / (1024 * 1024);

    let mut file = std::fs::File::create(output_path)?;
    let mut stream = response.bytes_stream();
    let mut downloaded: u64 = 0;
    let mut last_progress: u32 = 0;

    let model_name = model.to_string();
    let file_type_str = file_type.to_string();

    while let Some(chunk) = stream.next().await {
        let chunk = chunk?;
        file.write_all(&chunk)?;
        downloaded += chunk.len() as u64;

        let progress = ((downloaded as f64 / total_size as f64) * 100.0) as u32;
        if progress != last_progress {
            last_progress = progress;
            progress_callback(DownloadProgress {
                model: model_name.clone(),
                file_type: file_type_str.clone(),
                progress,
                downloaded_mb: downloaded / (1024 * 1024),
                total_mb,
            });
        }
    }

    println!("[DEBUG] model_manager: Download complete: {:?}", output_path);
    Ok(())
}

/// Extract a zip file to a directory
fn extract_zip(zip_path: &PathBuf, output_dir: &PathBuf) -> Result<()> {
    let file = std::fs::File::open(zip_path)?;
    let mut archive = zip::ZipArchive::new(file)?;

    for i in 0..archive.len() {
        let mut file = archive.by_index(i)?;
        let outpath = match file.enclosed_name() {
            Some(path) => output_dir.join(path),
            None => continue,
        };

        if file.name().ends_with('/') {
            std::fs::create_dir_all(&outpath)?;
        } else {
            if let Some(parent) = outpath.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let mut outfile = std::fs::File::create(&outpath)?;
            std::io::copy(&mut file, &mut outfile)?;
        }
    }

    println!("[DEBUG] model_manager: Extracted zip to {:?}", output_dir);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_models_defined() {
        assert!(!MODELS.is_empty());
        assert!(!COREML_MODELS.is_empty());

        // Verify all GGML models have Core ML counterparts
        for (name, _, _) in MODELS {
            let has_coreml = COREML_MODELS.iter().any(|(n, _, _)| n == name);
            assert!(has_coreml, "Model {} should have Core ML version", name);
        }
    }

    #[test]
    fn test_model_info() {
        let temp_dir = PathBuf::from("/tmp/whiskey-test-models");
        let models = list_models(&temp_dir);

        assert_eq!(models.len(), MODELS.len());

        let tiny = models.iter().find(|m| m.name == "tiny").unwrap();
        assert_eq!(tiny.ggml_size_mb, 75);
        assert!(!tiny.is_downloaded); // Temp dir shouldn't exist
    }

    #[test]
    fn test_all_model_sizes_defined() {
        // Verify all expected models are defined
        let expected_models = ["tiny", "base", "small", "medium", "large"];
        for name in expected_models {
            let found = MODELS.iter().any(|(n, _, _)| *n == name);
            assert!(found, "Model {} should be defined in MODELS", name);
        }
    }

    #[test]
    fn test_model_file_names_valid() {
        for (name, file, _) in MODELS {
            assert!(file.starts_with("ggml-"), "GGML file {} should start with 'ggml-'", file);
            assert!(file.ends_with(".bin"), "GGML file {} should end with '.bin'", file);
            assert!(file.contains(name) || name == &"large", "GGML file {} should contain model name {}", file, name);
        }
    }

    #[test]
    fn test_coreml_file_names_valid() {
        for (name, file, _) in COREML_MODELS {
            assert!(file.starts_with("ggml-"), "CoreML file {} should start with 'ggml-'", file);
            assert!(file.ends_with(".mlmodelc.zip"), "CoreML file {} should end with '.mlmodelc.zip'", file);
            assert!(file.contains(name) || name == &"large", "CoreML file {} should contain model name {}", file, name);
        }
    }

    #[test]
    fn test_model_sizes_reasonable() {
        // Verify model sizes are in expected ranges
        for (name, _, size) in MODELS {
            match *name {
                "tiny" => assert!(*size >= 50 && *size <= 100, "Tiny should be 50-100MB"),
                "base" => assert!(*size >= 100 && *size <= 200, "Base should be 100-200MB"),
                "small" => assert!(*size >= 400 && *size <= 600, "Small should be 400-600MB"),
                "medium" => assert!(*size >= 1000 && *size <= 2000, "Medium should be 1-2GB"),
                "large" => assert!(*size >= 2500 && *size <= 4000, "Large should be 2.5-4GB"),
                _ => panic!("Unknown model: {}", name),
            }
        }
    }

    #[test]
    fn test_download_urls_valid() {
        assert!(GGML_BASE_URL.starts_with("https://"));
        assert!(GGML_BASE_URL.contains("huggingface.co"));
        assert!(COREML_BASE_URL.starts_with("https://"));
        assert!(COREML_BASE_URL.contains("huggingface.co"));
    }

    #[test]
    fn test_list_models_with_existing_files() {
        // Create temp directory with fake model file
        let temp_dir = std::env::temp_dir().join("whiskey-test-model-list");
        let _ = fs::remove_dir_all(&temp_dir);
        fs::create_dir_all(&temp_dir).unwrap();

        // Create a fake GGML model file
        let ggml_file = temp_dir.join("ggml-tiny.bin");
        fs::write(&ggml_file, b"fake model content").unwrap();

        let models = list_models(&temp_dir);
        let tiny = models.iter().find(|m| m.name == "tiny").unwrap();

        assert!(tiny.is_downloaded);
        assert!(tiny.ggml_path.is_some());
        assert!(!tiny.has_coreml); // No CoreML dir created

        // Cleanup
        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_list_models_with_coreml() {
        // Create temp directory with fake CoreML model
        let temp_dir = std::env::temp_dir().join("whiskey-test-coreml-list");
        let _ = fs::remove_dir_all(&temp_dir);
        fs::create_dir_all(&temp_dir).unwrap();

        // Create a fake CoreML directory
        let coreml_dir = temp_dir.join("ggml-base-encoder.mlmodelc");
        fs::create_dir_all(&coreml_dir).unwrap();

        let models = list_models(&temp_dir);
        let base = models.iter().find(|m| m.name == "base").unwrap();

        assert!(base.has_coreml);
        assert!(base.coreml_path.is_some());

        // Cleanup
        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_delete_model() {
        // Create temp directory with fake model files
        let temp_dir = std::env::temp_dir().join("whiskey-test-delete");
        let _ = fs::remove_dir_all(&temp_dir);
        fs::create_dir_all(&temp_dir).unwrap();

        // Create fake GGML file
        let ggml_file = temp_dir.join("ggml-small.bin");
        fs::write(&ggml_file, b"fake model").unwrap();

        // Create fake CoreML directory
        let coreml_dir = temp_dir.join("ggml-small-encoder.mlmodelc");
        fs::create_dir_all(&coreml_dir).unwrap();
        fs::write(coreml_dir.join("model.bin"), b"fake coreml").unwrap();

        // Verify files exist
        assert!(ggml_file.exists());
        assert!(coreml_dir.exists());

        // Delete model
        delete_model(&temp_dir, "small").unwrap();

        // Verify files are deleted
        assert!(!ggml_file.exists());
        assert!(!coreml_dir.exists());

        // Cleanup
        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_delete_nonexistent_model() {
        let temp_dir = std::env::temp_dir().join("whiskey-test-delete-none");
        let _ = fs::remove_dir_all(&temp_dir);
        fs::create_dir_all(&temp_dir).unwrap();

        // Should not error when deleting non-existent model
        let result = delete_model(&temp_dir, "tiny");
        assert!(result.is_ok());

        // Cleanup
        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_model_info_serialization() {
        let info = ModelInfo {
            name: "test".to_string(),
            ggml_path: Some("/path/to/model.bin".to_string()),
            coreml_path: None,
            ggml_size_mb: 100,
            coreml_size_mb: 50,
            is_downloaded: true,
            has_coreml: false,
        };

        let json = serde_json::to_string(&info).unwrap();
        assert!(json.contains("\"name\":\"test\""));
        assert!(json.contains("\"is_downloaded\":true"));
        assert!(json.contains("\"has_coreml\":false"));
    }

    #[test]
    fn test_download_progress_serialization() {
        let progress = DownloadProgress {
            model: "base".to_string(),
            file_type: "ggml".to_string(),
            progress: 50,
            downloaded_mb: 71,
            total_mb: 142,
        };

        let json = serde_json::to_string(&progress).unwrap();
        assert!(json.contains("\"model\":\"base\""));
        assert!(json.contains("\"progress\":50"));
        assert!(json.contains("\"downloaded_mb\":71"));
    }

    #[tokio::test]
    async fn test_download_ggml_model_already_exists() {
        // Create temp directory with existing model
        let temp_dir = std::env::temp_dir().join("whiskey-test-dl-exists");
        let _ = fs::remove_dir_all(&temp_dir);
        fs::create_dir_all(&temp_dir).unwrap();

        // Create existing model file
        let ggml_file = temp_dir.join("ggml-tiny.bin");
        fs::write(&ggml_file, b"existing model content").unwrap();

        // Download should return immediately without re-downloading
        let result = download_ggml_model(&temp_dir, "tiny", |_| {}).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), ggml_file);

        // Cleanup
        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[tokio::test]
    async fn test_download_coreml_model_already_exists() {
        // Create temp directory with existing CoreML model
        let temp_dir = std::env::temp_dir().join("whiskey-test-coreml-exists");
        let _ = fs::remove_dir_all(&temp_dir);
        fs::create_dir_all(&temp_dir).unwrap();

        // Create existing CoreML directory
        let coreml_dir = temp_dir.join("ggml-base-encoder.mlmodelc");
        fs::create_dir_all(&coreml_dir).unwrap();

        // Download should return immediately without re-downloading
        let result = download_coreml_model(&temp_dir, "base", |_| {}).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), coreml_dir);

        // Cleanup
        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[tokio::test]
    async fn test_download_unknown_model_fails() {
        let temp_dir = std::env::temp_dir().join("whiskey-test-unknown");
        let _ = fs::remove_dir_all(&temp_dir);
        fs::create_dir_all(&temp_dir).unwrap();

        let result = download_ggml_model(&temp_dir, "nonexistent", |_| {}).await;
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Unknown model"));

        // Cleanup
        let _ = fs::remove_dir_all(&temp_dir);
    }
}
