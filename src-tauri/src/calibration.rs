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
}
