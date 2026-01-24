//! Voice calibration data structures for capturing user samples and optimizing transcription settings.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Standard sentences used for voice calibration.
/// These sentences are phonetically diverse to capture a wide range of speech patterns.
pub const CALIBRATION_SENTENCES: [&str; 3] = [
    "The quick brown fox jumps over the lazy dog.",
    "Please call Stella and ask her to bring these things.",
    "She sells seashells by the seashore.",
];

/// A single calibration sample containing the expected text and recorded audio.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct CalibrationSample {
    /// Index of the sentence in CALIBRATION_SENTENCES (0-2)
    pub sentence_id: u8,
    /// The expected transcription text
    pub expected_text: String,
    /// Raw audio samples at 16kHz
    pub audio_samples: Vec<f32>,
}

/// Progress information for an ongoing calibration session.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct CalibrationProgress {
    /// Current test iteration (1-indexed)
    pub current_test: u8,
    /// Total number of test iterations
    pub total_tests: u8,
    /// Current sentence being recorded (1-indexed)
    pub current_sentence: u8,
    /// Total number of sentences per test
    pub total_sentences: u8,
    /// Overall completion percentage (0.0 to 100.0)
    pub percent: f32,
    /// Current status of the calibration
    pub status: CalibrationStatus,
}

/// Status of a calibration session.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum CalibrationStatus {
    /// Calibration has not started
    Pending,
    /// Calibration is in progress
    Running,
    /// Calibration completed successfully
    Complete,
    /// Calibration failed
    Failed,
}

/// Optimal transcription settings determined by calibration.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct OptimalSettings {
    /// Whether noise reduction should be enabled
    pub noise_reduction_enabled: bool,
    /// Strength of noise reduction (0.0 to 1.0)
    pub noise_reduction_strength: f32,
    /// Entropy threshold for transcription
    pub entropy_threshold: f32,
}

/// Configuration to test during calibration
#[derive(Clone, Debug)]
struct BenchmarkConfig {
    noise_reduction_enabled: bool,
    noise_reduction_strength: f32,
    entropy_threshold: f32,
}

impl BenchmarkConfig {
    fn all_combinations() -> Vec<Self> {
        let mut configs = Vec::new();
        let entropy_values = [2.4, 2.8, 3.2];
        let nr_strengths = [0.3, 0.5, 0.7];

        // NR disabled: test entropy thresholds only (3 configs)
        for entropy in &entropy_values {
            configs.push(BenchmarkConfig {
                noise_reduction_enabled: false,
                noise_reduction_strength: 0.0,
                entropy_threshold: *entropy,
            });
        }

        // NR enabled: test all combinations (3 strengths × 3 entropy = 9 configs)
        for strength in &nr_strengths {
            for entropy in &entropy_values {
                configs.push(BenchmarkConfig {
                    noise_reduction_enabled: true,
                    noise_reduction_strength: *strength,
                    entropy_threshold: *entropy,
                });
            }
        }

        configs
    }
}

/// Calculates Word Error Rate (WER) between expected and actual transcriptions.
///
/// WER is calculated as: Levenshtein distance on words / expected word count
///
/// # Arguments
/// * `expected` - The expected transcription text
/// * `actual` - The actual transcription text from speech-to-text
///
/// # Returns
/// * `0.0` if both strings are empty or match exactly
/// * `1.0` if expected is empty but actual is not
/// * Otherwise, the ratio of word-level Levenshtein distance to expected word count
pub fn calculate_wer(expected: &str, actual: &str) -> f32 {
    let expected_lower = expected.to_lowercase();
    let actual_lower = actual.to_lowercase();
    let expected_words: Vec<&str> = expected_lower.split_whitespace().collect();
    let actual_words: Vec<&str> = actual_lower.split_whitespace().collect();

    let m = expected_words.len();
    let n = actual_words.len();

    // Handle empty strings
    if m == 0 && n == 0 {
        return 0.0;
    }
    if m == 0 {
        return 1.0;
    }

    // Dynamic programming for Levenshtein distance on word arrays
    let mut dp = vec![vec![0usize; n + 1]; m + 1];

    // Initialize first column (deletions from expected)
    for i in 0..=m {
        dp[i][0] = i;
    }

    // Initialize first row (insertions to match actual)
    for j in 0..=n {
        dp[0][j] = j;
    }

    // Fill the DP table
    for i in 1..=m {
        for j in 1..=n {
            if expected_words[i - 1] == actual_words[j - 1] {
                dp[i][j] = dp[i - 1][j - 1];
            } else {
                dp[i][j] = 1 + dp[i - 1][j - 1] // substitution
                    .min(dp[i - 1][j])          // deletion
                    .min(dp[i][j - 1]);         // insertion
            }
        }
    }

    dp[m][n] as f32 / m as f32
}

/// Results from a completed calibration session.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct CalibrationResult {
    /// When the calibration was completed
    pub completed_at: DateTime<Utc>,
    /// Number of audio samples used in calibration
    pub samples_used: u8,
    /// The optimal settings determined by calibration
    pub best_settings: OptimalSettings,
    /// Word Error Rate before calibration
    pub baseline_wer: f32,
    /// Word Error Rate after optimization
    pub optimized_wer: f32,
    /// Percentage improvement in WER
    pub improvement_percent: f32,
    /// Final status of the calibration
    pub status: CalibrationStatus,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calibration_sentences_exist() {
        assert_eq!(CALIBRATION_SENTENCES.len(), 3);
    }

    #[test]
    fn test_calibration_status_serialization() {
        let status = CalibrationStatus::Running;
        let json = serde_json::to_string(&status).unwrap();
        assert_eq!(json, "\"running\"");
    }

    #[test]
    fn test_optimal_settings_default() {
        let settings = OptimalSettings::default();
        assert!(!settings.noise_reduction_enabled);
        assert_eq!(settings.noise_reduction_strength, 0.0);
        assert_eq!(settings.entropy_threshold, 0.0);
    }

    #[test]
    fn test_calculate_wer_perfect() {
        let wer = calculate_wer("hello world", "hello world");
        assert_eq!(wer, 0.0);
    }

    #[test]
    fn test_calculate_wer_one_error() {
        let wer = calculate_wer("hello world", "hello there");
        assert!((wer - 0.5).abs() < 0.01); // 1 error / 2 words = 0.5
    }

    #[test]
    fn test_calculate_wer_all_wrong() {
        let wer = calculate_wer("hello world", "foo bar");
        assert_eq!(wer, 1.0);
    }

    #[test]
    fn test_benchmark_configs_count() {
        let configs = BenchmarkConfig::all_combinations();
        assert_eq!(configs.len(), 12); // 3 + 9 = 12
    }
}
