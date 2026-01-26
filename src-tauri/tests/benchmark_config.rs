//! Configurable benchmark for tuning Whisper settings.
//!
//! This benchmark tests different configurations and shows which settings
//! work best for different types of audio.
//!
//! Run with:
//! ```
//! cargo test --test benchmark_config compare_settings -- --ignored --nocapture
//! ```

use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::Command;
use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters};

// Local stub types for model-aware configuration (planned feature, not yet in main crate)
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ModelSize {
    Tiny,
    Base,
    Small,
    Medium,
    Large,
}

impl ModelSize {
    pub fn from_path(path: &str) -> Self {
        let path_lower = path.to_lowercase();
        if path_lower.contains("large") {
            ModelSize::Large
        } else if path_lower.contains("medium") {
            ModelSize::Medium
        } else if path_lower.contains("small") {
            ModelSize::Small
        } else if path_lower.contains("base") {
            ModelSize::Base
        } else {
            ModelSize::Tiny
        }
    }
}

#[derive(Debug, Clone)]
pub struct ModelConfig {
    pub beam_size: i32,
    pub temperature: f32,
    pub temperature_inc: f32,
    pub entropy_thold: f32,
    pub logprob_thold: f32,
    pub no_speech_thold: f32,
    pub suppress_nst: bool,
    pub initial_prompt: Option<String>,
}

impl ModelConfig {
    pub fn for_model_size(size: ModelSize) -> Self {
        match size {
            ModelSize::Large | ModelSize::Medium => Self {
                // Large models need minimal tuning
                beam_size: 5,
                temperature: 0.0,
                temperature_inc: 0.0,
                entropy_thold: 2.4,
                logprob_thold: -1.0,
                no_speech_thold: 0.6,
                suppress_nst: false,
                initial_prompt: None,
            },
            ModelSize::Small | ModelSize::Base | ModelSize::Tiny => Self {
                // Smaller models benefit from aggressive tuning
                beam_size: 8,
                temperature: 0.0,
                temperature_inc: 0.2,
                entropy_thold: 3.2,
                logprob_thold: -1.0,
                no_speech_thold: 0.6,
                suppress_nst: true,
                initial_prompt: Some("This is a clear voice dictation transcription.".to_string()),
            },
        }
    }
}

/// Configuration to test
#[derive(Clone, Debug)]
pub struct WhisperConfig {
    pub name: String,
    pub beam_size: i32,
    pub temperature: f32,
    pub temperature_inc: f32,
    pub entropy_thold: f32,
    pub logprob_thold: f32,
    pub no_speech_thold: f32,
    pub suppress_non_speech: bool,
    pub initial_prompt: Option<String>,
}

impl Default for WhisperConfig {
    fn default() -> Self {
        Self {
            name: "default".to_string(),
            beam_size: 8,  // Updated from 5 based on benchmark results
            temperature: 0.0,
            temperature_inc: 0.2,
            entropy_thold: 3.2,  // Updated from 2.4 based on benchmark: 11.6% vs 11.7% WER
            logprob_thold: -1.0,
            no_speech_thold: 0.6,
            suppress_non_speech: true,
            initial_prompt: Some("This is a clear voice dictation transcription.".to_string()),
        }
    }
}

impl WhisperConfig {
    pub fn apply(&self, params: &mut FullParams) {
        params.set_temperature(self.temperature);
        params.set_temperature_inc(self.temperature_inc);
        params.set_entropy_thold(self.entropy_thold);
        params.set_logprob_thold(self.logprob_thold);
        params.set_no_speech_thold(self.no_speech_thold);
        params.set_suppress_nst(self.suppress_non_speech);
        if let Some(ref prompt) = self.initial_prompt {
            params.set_initial_prompt(prompt);
        }
    }

    /// Create a WhisperConfig from the production ModelConfig for a given model size
    pub fn from_model_config(model_size: ModelSize) -> Self {
        let config = ModelConfig::for_model_size(model_size);
        Self {
            name: format!("model-aware ({:?})", model_size),
            beam_size: config.beam_size,
            temperature: config.temperature,
            temperature_inc: config.temperature_inc,
            entropy_thold: config.entropy_thold,
            logprob_thold: config.logprob_thold,
            no_speech_thold: config.no_speech_thold,
            suppress_non_speech: config.suppress_nst,
            initial_prompt: config.initial_prompt,
        }
    }
}

/// Detect model size from path (mirrors production logic)
fn detect_model_size(model_path: &str) -> ModelSize {
    ModelSize::from_path(model_path)
}

/// Predefined configurations to compare
pub fn get_test_configs(model_path: &str) -> Vec<WhisperConfig> {
    let model_size = detect_model_size(model_path);
    println!("Detected model size: {:?}", model_size);

    vec![
        // Baseline: minimal settings (what large models prefer)
        WhisperConfig {
            name: "baseline (no enhancements)".to_string(),
            beam_size: 5,
            temperature: 0.0,
            temperature_inc: 0.0,
            entropy_thold: 2.4,
            logprob_thold: -1.0,
            no_speech_thold: 0.6,
            suppress_non_speech: false,
            initial_prompt: None,
        },

        // NEW: Model-aware config from production code
        // This should match baseline for large models, aggressive for tiny
        WhisperConfig::from_model_config(model_size),

        // Old "current" settings (aggressive tuning for all models)
        WhisperConfig {
            name: "old-current (aggressive for all)".to_string(),
            ..Default::default()
        },

        // For comparison: what tiny models get
        WhisperConfig::from_model_config(ModelSize::Tiny),

        // For comparison: what large models get
        WhisperConfig::from_model_config(ModelSize::Large),

        // Higher beam size
        WhisperConfig {
            name: "beam_size=10".to_string(),
            beam_size: 10,
            ..Default::default()
        },

        // Without suppress_non_speech
        WhisperConfig {
            name: "no suppress_non_speech".to_string(),
            suppress_non_speech: false,
            ..Default::default()
        },

        // Without initial prompt
        WhisperConfig {
            name: "no initial_prompt".to_string(),
            initial_prompt: None,
            ..Default::default()
        },

        // Stricter entropy threshold
        WhisperConfig {
            name: "entropy_thold=2.0 (stricter)".to_string(),
            entropy_thold: 2.0,
            ..Default::default()
        },

        // Looser entropy threshold
        WhisperConfig {
            name: "entropy_thold=3.0 (looser)".to_string(),
            entropy_thold: 3.0,
            ..Default::default()
        },
    ]
}

/// Result for a single configuration
#[derive(Debug, Clone)]
pub struct ConfigResult {
    pub config_name: String,
    pub wer: f32,
    pub perfect_count: usize,
    pub good_count: usize,
    pub poor_count: usize,
    pub total_words: usize,
    pub total_errors: usize,
    pub avg_time_ms: f32,
}

/// Normalize text for WER calculation
fn normalize_for_wer(text: &str) -> Vec<String> {
    text.to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || c.is_whitespace())
        .collect::<String>()
        .split_whitespace()
        .map(|s| s.to_string())
        .collect()
}

/// Calculate WER
fn calculate_wer(expected: &str, actual: &str) -> (f32, usize, usize) {
    let expected_words = normalize_for_wer(expected);
    let actual_words = normalize_for_wer(actual);

    if expected_words.is_empty() {
        return (if actual_words.is_empty() { 0.0 } else { 1.0 }, 0, actual_words.len());
    }

    let m = expected_words.len();
    let n = actual_words.len();
    let mut dp = vec![vec![0usize; n + 1]; m + 1];

    for i in 0..=m { dp[i][0] = i; }
    for j in 0..=n { dp[0][j] = j; }

    for i in 1..=m {
        for j in 1..=n {
            let cost = if expected_words[i - 1] == actual_words[j - 1] { 0 } else { 1 };
            dp[i][j] = (dp[i - 1][j] + 1)
                .min(dp[i][j - 1] + 1)
                .min(dp[i - 1][j - 1] + cost);
        }
    }

    let errors = dp[m][n];
    (errors as f32 / m as f32, m, errors)
}

/// Get model path
fn get_model_path() -> Option<PathBuf> {
    if let Ok(home) = std::env::var("HOME") {
        // Check for WHISKEY_MODEL env var first, then default order
        let models = if let Ok(model) = std::env::var("WHISKEY_MODEL") {
            vec![model]
        } else {
            vec!["tiny".to_string(), "base".to_string(), "small".to_string()]
        };
        for model in models {
            let path = PathBuf::from(format!(
                "{}/Library/Application Support/com.whiskey.voice/models/ggml-{}.bin",
                home, model
            ));
            if path.exists() {
                return Some(path);
            }
        }
    }
    None
}

/// Get LibriSpeech directory
fn get_librispeech_dir() -> Option<PathBuf> {
    let dir = std::env::temp_dir()
        .join("whiskey_librispeech")
        .join("LibriSpeech")
        .join("test-clean");
    if dir.exists() { Some(dir) } else { None }
}

/// Convert FLAC to samples
fn convert_flac_to_samples(flac_path: &PathBuf) -> Option<Vec<f32>> {
    let temp_wav = std::env::temp_dir().join("whiskey_config_temp.wav");

    let result = Command::new("ffmpeg")
        .args(["-y", "-i", flac_path.to_str()?, "-ar", "16000", "-ac", "1", "-f", "wav", temp_wav.to_str()?])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();

    if result.is_err() || !result.unwrap().success() {
        return None;
    }

    let mut file = File::open(&temp_wav).ok()?;
    let mut wav_data = Vec::new();
    file.read_to_end(&mut wav_data).ok()?;
    let _ = fs::remove_file(&temp_wav);

    let mut data_start = 0;
    for i in 0..wav_data.len().saturating_sub(4) {
        if &wav_data[i..i+4] == b"data" {
            data_start = i + 8;
            break;
        }
    }
    if data_start == 0 { return None; }

    let samples: Vec<f32> = wav_data[data_start..]
        .chunks_exact(2)
        .map(|chunk| {
            let sample = i16::from_le_bytes([chunk[0], chunk[1]]);
            sample as f32 / 32768.0
        })
        .collect();

    Some(samples)
}

/// Load LibriSpeech samples
fn load_samples(base_dir: &PathBuf, max_samples: usize) -> Vec<(String, Vec<f32>, String)> {
    let mut samples = Vec::new();

    let speakers = match fs::read_dir(base_dir) {
        Ok(d) => d,
        Err(_) => return samples,
    };

    'outer: for speaker_entry in speakers.flatten() {
        let speaker_path = speaker_entry.path();
        if !speaker_path.is_dir() { continue; }

        let chapters = match fs::read_dir(&speaker_path) {
            Ok(d) => d,
            Err(_) => continue,
        };

        for chapter_entry in chapters.flatten() {
            let chapter_path = chapter_entry.path();
            if !chapter_path.is_dir() { continue; }

            let trans_files: Vec<_> = fs::read_dir(&chapter_path)
                .ok()
                .map(|entries| entries.flatten()
                    .filter(|e| e.path().extension().map(|x| x == "txt").unwrap_or(false))
                    .collect())
                .unwrap_or_default();

            let trans_file = match trans_files.first() {
                Some(f) => f.path(),
                None => continue,
            };

            let trans_content = match fs::read_to_string(&trans_file) {
                Ok(c) => c,
                Err(_) => continue,
            };

            for line in trans_content.lines() {
                if samples.len() >= max_samples { break 'outer; }

                let parts: Vec<&str> = line.splitn(2, ' ').collect();
                if parts.len() != 2 { continue; }

                let utterance_id = parts[0];
                let transcript = parts[1].to_lowercase();

                let flac_path = chapter_path.join(format!("{}.flac", utterance_id));
                if !flac_path.exists() { continue; }

                let audio = match convert_flac_to_samples(&flac_path) {
                    Some(a) => a,
                    None => continue,
                };

                samples.push((utterance_id.to_string(), audio, transcript));
            }
        }
    }

    samples
}

/// Run benchmark with a specific configuration
fn benchmark_config(
    ctx: &WhisperContext,
    samples: &[(String, Vec<f32>, String)],
    config: &WhisperConfig,
) -> ConfigResult {
    let mut total_words = 0usize;
    let mut total_errors = 0usize;
    let mut perfect = 0usize;
    let mut good = 0usize;
    let mut poor = 0usize;
    let mut total_time_ms = 0f32;

    for (_name, audio, expected) in samples {
        let start = std::time::Instant::now();

        let mut state = match ctx.create_state() {
            Ok(s) => s,
            Err(_) => continue,
        };

        let mut params = FullParams::new(SamplingStrategy::BeamSearch {
            beam_size: config.beam_size,
            patience: 1.0,
        });
        params.set_language(Some("en"));
        params.set_print_special(false);
        params.set_print_progress(false);
        params.set_print_realtime(false);
        params.set_print_timestamps(false);
        config.apply(&mut params);

        if state.full(params, audio).is_err() {
            continue;
        }

        let mut actual = String::new();
        let num_segments = state.full_n_segments();
        for j in 0..num_segments {
            if let Some(seg) = state.get_segment(j) {
                actual.push_str(&seg.to_string());
            }
        }
        let actual = actual.trim().to_lowercase();

        let elapsed = start.elapsed();
        total_time_ms += elapsed.as_secs_f32() * 1000.0;

        let (wer, words, errors) = calculate_wer(expected, &actual);
        total_words += words;
        total_errors += errors;

        if wer == 0.0 {
            perfect += 1;
        } else if wer < 0.2 {
            good += 1;
        } else {
            poor += 1;
        }
    }

    let overall_wer = if total_words > 0 {
        total_errors as f32 / total_words as f32
    } else {
        0.0
    };

    ConfigResult {
        config_name: config.name.clone(),
        wer: overall_wer,
        perfect_count: perfect,
        good_count: good,
        poor_count: poor,
        total_words,
        total_errors,
        avg_time_ms: total_time_ms / samples.len() as f32,
    }
}

/// Compare multiple configurations
pub fn compare_configurations(num_samples: usize) {
    println!("\n=== Whisper Configuration Comparison ===\n");

    // Check LibriSpeech
    let librispeech_dir = match get_librispeech_dir() {
        Some(dir) => dir,
        None => {
            println!("LibriSpeech not found. Run benchmark_librispeech_small first to download it.");
            return;
        }
    };

    // Load samples
    println!("Loading {} samples...", num_samples);
    let samples = load_samples(&librispeech_dir, num_samples);
    if samples.is_empty() {
        println!("No samples loaded!");
        return;
    }
    println!("Loaded {} samples\n", samples.len());

    // Get model
    let model_path = match get_model_path() {
        Some(p) => {
            println!("Using model: {:?}\n", p);
            p
        }
        None => {
            println!("No model found!");
            return;
        }
    };

    // Initialize Whisper
    let ctx = match WhisperContext::new_with_params(
        &model_path.to_string_lossy(),
        WhisperContextParameters::default(),
    ) {
        Ok(c) => c,
        Err(e) => {
            println!("Failed to load model: {}", e);
            return;
        }
    };

    // Test each configuration
    let configs = get_test_configs(&model_path.to_string_lossy());
    let mut results: Vec<ConfigResult> = Vec::new();

    for (i, config) in configs.iter().enumerate() {
        print!("Testing [{}/{}] {}... ", i + 1, configs.len(), config.name);
        std::io::stdout().flush().ok();

        let result = benchmark_config(&ctx, &samples, config);
        println!("WER: {:.1}%", result.wer * 100.0);
        results.push(result);
    }

    // Sort by WER (best first)
    results.sort_by(|a, b| a.wer.partial_cmp(&b.wer).unwrap());

    // Print comparison table
    println!("\n=== Results (sorted by WER) ===\n");
    println!("{:<35} {:>8} {:>8} {:>8} {:>8} {:>10}",
        "Configuration", "WER", "Perfect", "Good", "Poor", "Avg Time");
    println!("{}", "-".repeat(85));

    for result in &results {
        let total = result.perfect_count + result.good_count + result.poor_count;
        println!("{:<35} {:>7.1}% {:>7} {:>8} {:>8} {:>8.0}ms",
            result.config_name,
            result.wer * 100.0,
            result.perfect_count,
            result.good_count,
            result.poor_count,
            result.avg_time_ms,
        );
    }

    // Recommendations
    println!("\n=== Recommendations ===\n");

    let best = &results[0];
    let baseline = results.iter().find(|r| r.config_name.contains("baseline")).unwrap_or(&results[0]);
    let model_aware = results.iter().find(|r| r.config_name.starts_with("model-aware")).unwrap_or(&results[0]);
    let old_current = results.iter().find(|r| r.config_name.contains("old-current")).unwrap_or(&results[0]);

    println!("Best configuration: {}", best.config_name);
    println!("  WER: {:.1}% ({:.1}% better than baseline)",
        best.wer * 100.0,
        (baseline.wer - best.wer) * 100.0);

    println!("\n=== Model-Aware Config Analysis ===\n");
    println!("Model-aware config: {} -> {:.1}% WER", model_aware.config_name, model_aware.wer * 100.0);
    println!("Old aggressive config: {} -> {:.1}% WER", old_current.config_name, old_current.wer * 100.0);
    println!("Baseline (minimal): {} -> {:.1}% WER", baseline.config_name, baseline.wer * 100.0);

    let model_aware_vs_old = (old_current.wer - model_aware.wer) * 100.0;
    if model_aware_vs_old > 0.1 {
        println!("\n✓ Model-aware config IMPROVES by {:.1}% vs old aggressive config", model_aware_vs_old);
    } else if model_aware_vs_old < -0.1 {
        println!("\n✗ Model-aware config WORSENS by {:.1}% vs old aggressive config", -model_aware_vs_old);
    } else {
        println!("\n≈ Model-aware config performs similar to old aggressive config");
    }

    // Find impact of each setting
    println!("\nSetting Impact Analysis (vs model-aware):");

    for result in &results {
        if result.config_name == model_aware.config_name { continue; }

        let diff = (result.wer - model_aware.wer) * 100.0;
        let impact = if diff < -0.5 {
            format!("✓ IMPROVES by {:.1}%", -diff)
        } else if diff > 0.5 {
            format!("✗ WORSENS by {:.1}%", diff)
        } else {
            "≈ No significant impact".to_string()
        };

        println!("  {} vs model-aware: {}", result.config_name, impact);
    }
}

#[test]
#[ignore]
fn compare_settings() {
    compare_configurations(50);
}

#[test]
#[ignore]
fn compare_settings_thorough() {
    compare_configurations(100);
}
