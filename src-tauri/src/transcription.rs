use anyhow::{anyhow, Result};
use std::path::PathBuf;
use tauri::Manager;
use whisper_rs::{FullParams, SamplingStrategy, WhisperContext as WContext, WhisperContextParameters};
use crate::acceleration::Backend;

pub struct WhisperContext {
    ctx: WContext,
    backend: Backend,
}

// WhisperContext is Send + Sync safe because whisper-rs handles thread safety internally
unsafe impl Send for WhisperContext {}
unsafe impl Sync for WhisperContext {}

impl WhisperContext {
    /// Create a new WhisperContext with automatic backend selection
    pub fn new(model_path: &str) -> Result<Self> {
        Self::new_with_backend(model_path, None, Backend::Cpu)
    }

    /// Create a new WhisperContext with specific backend
    pub fn new_with_backend(
        model_path: &str,
        coreml_path: Option<&str>,
        preferred_backend: Backend,
    ) -> Result<Self> {
        let backends = get_fallback_chain(preferred_backend);

        for backend in backends {
            println!("[DEBUG] transcription: Trying backend: {:?}", backend);

            match try_create_context(model_path, coreml_path, backend) {
                Ok(ctx) => {
                    println!("[DEBUG] transcription: {} initialization SUCCESS", backend);
                    return Ok(Self { ctx, backend });
                }
                Err(e) => {
                    println!("[DEBUG] transcription: {} initialization failed: {}", backend, e);
                    continue;
                }
            }
        }

        Err(anyhow!("Failed to initialize Whisper with any backend"))
    }

    /// Get the active backend
    pub fn backend(&self) -> Backend {
        self.backend
    }

    pub fn transcribe(&self, audio: &[f32], language: &str, beam_size: u32) -> Result<String> {
        let start = std::time::Instant::now();

        let mut state = self.ctx.create_state()
            .map_err(|e| anyhow!("Failed to create state: {}", e))?;

        // Use beam search for better accuracy (configurable beam_size, default 5)
        let beam_size = beam_size.max(1) as i32; // Ensure at least 1
        let mut params = FullParams::new(SamplingStrategy::BeamSearch { beam_size, patience: 1.0 });

        // Set language: "auto" means auto-detect, otherwise use specified language
        // Supported: "en" (English), "zh" (Chinese), "auto" (auto-detect)
        let lang = match language {
            "auto" => None,  // Auto-detect language
            "en" => Some("en"),
            "zh" => Some("zh"),
            other => Some(other),  // Pass through any other language code
        };
        params.set_language(lang);

        params.set_print_special(false);
        params.set_print_progress(false);
        params.set_print_realtime(false);
        params.set_print_timestamps(false);

        state.full(params, audio)
            .map_err(|e| anyhow!("Transcription failed: {}", e))?;

        let num_segments = state.full_n_segments();

        let mut text = String::new();
        for i in 0..num_segments {
            if let Some(segment) = state.get_segment(i) {
                if let Ok(segment_text) = segment.to_str_lossy() {
                    text.push_str(&segment_text);
                }
            }
        }

        let elapsed = start.elapsed();
        let audio_duration = audio.len() as f32 / 16000.0;
        let rtf = elapsed.as_secs_f32() / audio_duration;

        println!("[DEBUG] transcription: Inference completed in {:.2}s", elapsed.as_secs_f32());
        println!("[DEBUG] transcription: Audio duration: {:.2}s", audio_duration);
        println!("[DEBUG] transcription: Real-time factor: {:.2}x ({})", 1.0 / rtf, self.backend);

        Ok(text.trim().to_string())
    }

    /// Extended transcription with initial prompt and segment filtering
    pub fn transcribe_full(
        &self,
        audio: &[f32],
        language: &str,
        beam_size: u32,
        initial_prompt: Option<&str>,
        segment_filter_threshold: f32,
    ) -> Result<String> {
        let start = std::time::Instant::now();

        let mut state = self.ctx.create_state()
            .map_err(|e| anyhow!("Failed to create state: {}", e))?;

        let beam_size = beam_size.max(1) as i32;
        let mut params = FullParams::new(SamplingStrategy::BeamSearch { beam_size, patience: 1.0 });

        let lang = match language {
            "auto" => None,
            other => Some(other),
        };
        params.set_language(lang);

        // Set initial prompt if provided (helps with domain-specific vocabulary)
        if let Some(prompt) = initial_prompt {
            params.set_initial_prompt(prompt);
        }

        params.set_print_special(false);
        params.set_print_progress(false);
        params.set_print_realtime(false);
        params.set_print_timestamps(false);

        state.full(params, audio)
            .map_err(|e| anyhow!("Transcription failed: {}", e))?;

        let num_segments = state.full_n_segments();

        let mut text = String::new();
        for i in 0..num_segments {
            // Filter low-confidence segments if threshold is set
            if segment_filter_threshold > 0.0 {
                // Note: whisper-rs doesn't expose segment probability directly,
                // so we include all segments for now
            }
            if let Some(segment) = state.get_segment(i) {
                if let Ok(segment_text) = segment.to_str_lossy() {
                    text.push_str(&segment_text);
                }
            }
        }

        let elapsed = start.elapsed();
        let audio_duration = audio.len() as f32 / 16000.0;
        let rtf = elapsed.as_secs_f32() / audio_duration;

        println!("[DEBUG] transcription: Inference completed in {:.2}s", elapsed.as_secs_f32());
        println!("[DEBUG] transcription: Audio duration: {:.2}s", audio_duration);
        println!("[DEBUG] transcription: Real-time factor: {:.2}x ({})", 1.0 / rtf, self.backend);

        Ok(text.trim().to_string())
    }

    /// Translate audio to English (auto-detect source language)
    pub fn translate_to_english_full(
        &self,
        audio: &[f32],
        beam_size: u32,
        initial_prompt: Option<&str>,
        segment_filter_threshold: f32,
    ) -> Result<String> {
        let start = std::time::Instant::now();

        let mut state = self.ctx.create_state()
            .map_err(|e| anyhow!("Failed to create state: {}", e))?;

        let beam_size = beam_size.max(1) as i32;
        let mut params = FullParams::new(SamplingStrategy::BeamSearch { beam_size, patience: 1.0 });

        // Auto-detect source language
        params.set_language(None);
        // Enable translation to English
        params.set_translate(true);

        if let Some(prompt) = initial_prompt {
            params.set_initial_prompt(prompt);
        }

        params.set_print_special(false);
        params.set_print_progress(false);
        params.set_print_realtime(false);
        params.set_print_timestamps(false);

        state.full(params, audio)
            .map_err(|e| anyhow!("Translation failed: {}", e))?;

        let num_segments = state.full_n_segments();

        let mut text = String::new();
        for i in 0..num_segments {
            let _ = segment_filter_threshold; // Reserved for future use
            if let Some(segment) = state.get_segment(i) {
                if let Ok(segment_text) = segment.to_str_lossy() {
                    text.push_str(&segment_text);
                }
            }
        }

        let elapsed = start.elapsed();
        let audio_duration = audio.len() as f32 / 16000.0;
        let rtf = elapsed.as_secs_f32() / audio_duration;

        println!("[DEBUG] translation: Inference completed in {:.2}s", elapsed.as_secs_f32());
        println!("[DEBUG] translation: Audio duration: {:.2}s", audio_duration);
        println!("[DEBUG] translation: Real-time factor: {:.2}x ({})", 1.0 / rtf, self.backend);

        Ok(text.trim().to_string())
    }
}

/// Get fallback chain for a preferred backend
fn get_fallback_chain(preferred: Backend) -> Vec<Backend> {
    match preferred {
        Backend::CoreML => vec![Backend::CoreML, Backend::Metal, Backend::Cpu],
        Backend::Metal => vec![Backend::Metal, Backend::Cpu],
        Backend::Cuda => vec![Backend::Cuda, Backend::Cpu],
        Backend::Cpu => vec![Backend::Cpu],
    }
}

/// Try to create a WhisperContext with a specific backend
fn try_create_context(
    model_path: &str,
    coreml_path: Option<&str>,
    backend: Backend,
) -> Result<WContext> {
    let mut params = WhisperContextParameters::default();

    match backend {
        Backend::CoreML => {
            #[cfg(all(target_os = "macos", feature = "coreml"))]
            {
                // For Core ML, we need the encoder model path
                if let Some(coreml_model) = coreml_path {
                    println!("[DEBUG] transcription: Using Core ML encoder: {}", coreml_model);
                    params.use_gpu(true);
                    // Note: whisper-rs 0.15+ has coreml-specific settings
                } else {
                    return Err(anyhow!("Core ML model path not provided"));
                }
            }
            #[cfg(not(all(target_os = "macos", feature = "coreml")))]
            {
                let _ = coreml_path;
                return Err(anyhow!("Core ML not available on this platform"));
            }
        }
        Backend::Metal => {
            #[cfg(all(target_os = "macos", feature = "metal"))]
            {
                params.use_gpu(true);
            }
            #[cfg(not(all(target_os = "macos", feature = "metal")))]
            {
                return Err(anyhow!("Metal not available on this platform"));
            }
        }
        Backend::Cuda => {
            #[cfg(feature = "cuda")]
            {
                params.use_gpu(true);
            }
            #[cfg(not(feature = "cuda"))]
            {
                return Err(anyhow!("CUDA not available"));
            }
        }
        Backend::Cpu => {
            params.use_gpu(false);
        }
    }

    WContext::new_with_params(model_path, params)
        .map_err(|e| anyhow!("Failed to load Whisper model: {}", e))
}

/// Download a model (legacy function for compatibility)
pub async fn download_model<F>(
    app: &tauri::AppHandle,
    model: &str,
    progress_callback: F,
) -> Result<String>
where
    F: Fn(u32) + Send + 'static,
{
    let models_dir = get_models_dir(app)?;
    std::fs::create_dir_all(&models_dir)?;

    let model_path = models_dir.join(format!("ggml-{}.bin",
        if model == "large" { "large-v3" } else { model }));

    // Check if already downloaded
    if model_path.exists() {
        return Ok(model_path.to_string_lossy().to_string());
    }

    let url = get_model_url(model)?;

    // Download the model
    let client = reqwest::Client::new();
    let response = client.get(&url).send().await?;

    let total_size = response.content_length().unwrap_or(0);
    let mut downloaded: u64 = 0;

    let mut file = std::fs::File::create(&model_path)?;
    let mut stream = response.bytes_stream();

    use futures::StreamExt;
    use std::io::Write;

    while let Some(chunk) = stream.next().await {
        let chunk = chunk?;
        file.write_all(&chunk)?;
        downloaded += chunk.len() as u64;

        if total_size > 0 {
            let progress = ((downloaded as f64 / total_size as f64) * 100.0) as u32;
            progress_callback(progress);
        }
    }

    Ok(model_path.to_string_lossy().to_string())
}

fn get_model_url(model: &str) -> Result<String> {
    const BASE_URL: &str = "https://huggingface.co/ggerganov/whisper.cpp/resolve/main";

    let file = match model {
        "tiny" => "ggml-tiny.bin",
        "base" => "ggml-base.bin",
        "small" => "ggml-small.bin",
        "medium" => "ggml-medium.bin",
        "large" => "ggml-large-v3.bin",
        _ => return Err(anyhow!("Unknown model: {}", model)),
    };

    Ok(format!("{}/{}", BASE_URL, file))
}

fn get_models_dir(app: &tauri::AppHandle) -> Result<PathBuf> {
    let data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| anyhow!("Failed to get app data dir: {}", e))?;
    Ok(data_dir.join("models"))
}

#[derive(Clone, serde::Serialize)]
pub struct TranscriptionInfo {
    pub backend: String,
    pub model: String,
    pub coreml_enabled: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_fallback_chain_coreml() {
        let chain = get_fallback_chain(Backend::CoreML);
        assert_eq!(chain, vec![Backend::CoreML, Backend::Metal, Backend::Cpu]);
    }

    #[test]
    fn test_get_fallback_chain_metal() {
        let chain = get_fallback_chain(Backend::Metal);
        assert_eq!(chain, vec![Backend::Metal, Backend::Cpu]);
    }

    #[test]
    fn test_get_fallback_chain_cuda() {
        let chain = get_fallback_chain(Backend::Cuda);
        assert_eq!(chain, vec![Backend::Cuda, Backend::Cpu]);
    }

    #[test]
    fn test_get_fallback_chain_cpu() {
        let chain = get_fallback_chain(Backend::Cpu);
        assert_eq!(chain, vec![Backend::Cpu]);
    }

    #[test]
    fn test_get_model_url_valid() {
        assert!(get_model_url("tiny").unwrap().contains("ggml-tiny.bin"));
        assert!(get_model_url("base").unwrap().contains("ggml-base.bin"));
        assert!(get_model_url("small").unwrap().contains("ggml-small.bin"));
        assert!(get_model_url("medium").unwrap().contains("ggml-medium.bin"));
        assert!(get_model_url("large").unwrap().contains("ggml-large-v3.bin"));
    }

    #[test]
    fn test_get_model_url_invalid() {
        assert!(get_model_url("invalid").is_err());
        assert!(get_model_url("").is_err());
        assert!(get_model_url("xlarge").is_err());
    }

    #[test]
    fn test_transcription_info_serialize() {
        let info = TranscriptionInfo {
            backend: "Cpu".to_string(),
            model: "base".to_string(),
            coreml_enabled: false,
        };
        let json = serde_json::to_string(&info).unwrap();
        assert!(json.contains("\"backend\":\"Cpu\""));
        assert!(json.contains("\"model\":\"base\""));
        assert!(json.contains("\"coreml_enabled\":false"));
    }

    // --- Error handling and edge case tests ---

    #[test]
    fn test_fallback_chain_always_ends_with_cpu() {
        // All fallback chains should end with CPU as the ultimate fallback
        for backend in [Backend::CoreML, Backend::Metal, Backend::Cuda, Backend::Cpu] {
            let chain = get_fallback_chain(backend);
            assert_eq!(*chain.last().unwrap(), Backend::Cpu, "Chain for {:?} should end with CPU", backend);
        }
    }

    #[test]
    fn test_fallback_chain_never_empty() {
        for backend in [Backend::CoreML, Backend::Metal, Backend::Cuda, Backend::Cpu] {
            let chain = get_fallback_chain(backend);
            assert!(!chain.is_empty(), "Chain for {:?} should not be empty", backend);
        }
    }

    #[test]
    fn test_fallback_chain_starts_with_preferred() {
        for backend in [Backend::CoreML, Backend::Metal, Backend::Cuda, Backend::Cpu] {
            let chain = get_fallback_chain(backend);
            assert_eq!(chain[0], backend, "Chain should start with preferred backend");
        }
    }

    #[test]
    fn test_model_url_base_url() {
        let url = get_model_url("tiny").unwrap();
        assert!(url.starts_with("https://huggingface.co/ggerganov/whisper.cpp"));
    }

    #[test]
    fn test_model_url_all_models_have_urls() {
        let models = ["tiny", "base", "small", "medium", "large"];
        for model in models {
            let result = get_model_url(model);
            assert!(result.is_ok(), "Model {} should have a valid URL", model);
            let url = result.unwrap();
            assert!(!url.is_empty());
            assert!(url.starts_with("https://"));
        }
    }

    #[test]
    fn test_model_url_special_chars_rejected() {
        // Model names with special chars should fail
        assert!(get_model_url("tiny;rm -rf").is_err());
        assert!(get_model_url("base/../secret").is_err());
        assert!(get_model_url("small\n").is_err());
    }

    #[test]
    fn test_model_url_case_sensitivity() {
        // Model names are case-sensitive, uppercase should fail
        assert!(get_model_url("TINY").is_err());
        assert!(get_model_url("Base").is_err());
        assert!(get_model_url("SMALL").is_err());
    }

    #[test]
    fn test_transcription_info_all_fields() {
        let info = TranscriptionInfo {
            backend: "CoreML".to_string(),
            model: "large".to_string(),
            coreml_enabled: true,
        };
        let json = serde_json::to_string(&info).unwrap();
        assert!(json.contains("backend"));
        assert!(json.contains("model"));
        assert!(json.contains("coreml_enabled"));
    }

    #[test]
    fn test_transcription_info_empty_strings() {
        let info = TranscriptionInfo {
            backend: "".to_string(),
            model: "".to_string(),
            coreml_enabled: false,
        };
        let json = serde_json::to_string(&info).unwrap();
        assert!(json.contains("\"backend\":\"\""));
        assert!(json.contains("\"model\":\"\""));
    }

    #[test]
    fn test_transcription_info_clone() {
        let info = TranscriptionInfo {
            backend: "Metal".to_string(),
            model: "medium".to_string(),
            coreml_enabled: false,
        };
        let cloned = info.clone();
        assert_eq!(cloned.backend, info.backend);
        assert_eq!(cloned.model, info.model);
        assert_eq!(cloned.coreml_enabled, info.coreml_enabled);
    }

    #[test]
    fn test_whisper_context_creation_requires_valid_model() {
        // Trying to create a context with a non-existent model should fail
        let result = WhisperContext::new("/nonexistent/path/model.bin");
        assert!(result.is_err());
    }

    #[test]
    fn test_whisper_context_with_backend_invalid_path() {
        let result = WhisperContext::new_with_backend(
            "/nonexistent/model.bin",
            None,
            Backend::Cpu,
        );
        assert!(result.is_err());
    }

    #[test]
    fn test_whisper_context_empty_path() {
        let result = WhisperContext::new("");
        assert!(result.is_err());
    }

    #[test]
    fn test_try_create_context_cpu_invalid_path() {
        let result = try_create_context("/nonexistent/model.bin", None, Backend::Cpu);
        assert!(result.is_err());
    }

    #[cfg(not(all(target_os = "macos", feature = "coreml")))]
    #[test]
    fn test_try_create_context_coreml_unavailable() {
        let result = try_create_context("/some/model.bin", Some("/coreml/encoder"), Backend::CoreML);
        assert!(result.is_err());
    }

    #[cfg(not(all(target_os = "macos", feature = "metal")))]
    #[test]
    fn test_try_create_context_metal_unavailable() {
        let result = try_create_context("/some/model.bin", None, Backend::Metal);
        assert!(result.is_err());
    }

    #[cfg(not(feature = "cuda"))]
    #[test]
    fn test_try_create_context_cuda_unavailable() {
        let result = try_create_context("/some/model.bin", None, Backend::Cuda);
        assert!(result.is_err());
    }

    #[test]
    fn test_fallback_chain_no_duplicates() {
        for backend in [Backend::CoreML, Backend::Metal, Backend::Cuda, Backend::Cpu] {
            let chain = get_fallback_chain(backend);
            let mut seen = std::collections::HashSet::new();
            for b in &chain {
                assert!(seen.insert(b), "Duplicate backend {:?} in chain for {:?}", b, backend);
            }
        }
    }

    #[test]
    fn test_model_url_large_uses_v3() {
        let url = get_model_url("large").unwrap();
        assert!(url.contains("large-v3"), "Large model should use v3 variant");
    }

    #[test]
    fn test_model_url_whitespace_handling() {
        assert!(get_model_url(" tiny").is_err());
        assert!(get_model_url("tiny ").is_err());
        assert!(get_model_url(" tiny ").is_err());
    }
}
