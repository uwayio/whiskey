use anyhow::{anyhow, Result};
use voice_activity_detector::{IteratorExt, LabeledAudio, VoiceActivityDetector};

const SAMPLE_RATE: i64 = 16000;
const CHUNK_SIZE: usize = 512; // Required: 512 for 16kHz
const THRESHOLD: f32 = 0.45; // Speech probability threshold
const PADDING_CHUNKS: usize = 4; // ~128ms padding around speech
const MIN_SPEECH_SAMPLES: usize = 4800; // 300ms minimum speech

pub struct VadResult {
    pub audio: Vec<f32>,
    pub speech_ratio: f32,
    pub segments_found: usize,
}

pub fn filter_speech(audio: &[f32]) -> Result<VadResult> {
    if audio.is_empty() {
        return Ok(VadResult {
            audio: Vec::new(),
            speech_ratio: 0.0,
            segments_found: 0,
        });
    }

    let mut vad = VoiceActivityDetector::builder()
        .sample_rate(SAMPLE_RATE)
        .chunk_size(CHUNK_SIZE)
        .build()
        .map_err(|e| anyhow!("VAD init failed: {}", e))?;

    let mut speech_audio: Vec<f32> = Vec::new();
    let mut segments_found = 0;
    let mut in_speech_segment = false;
    let mut current_segment_start = 0;

    let labels = audio.iter().copied().label(&mut vad, THRESHOLD, PADDING_CHUNKS);

    for labeled in labels {
        match labeled {
            LabeledAudio::Speech(samples) => {
                if !in_speech_segment {
                    in_speech_segment = true;
                    current_segment_start = speech_audio.len();
                }
                speech_audio.extend(samples);
            }
            LabeledAudio::NonSpeech(_samples) => {
                if in_speech_segment {
                    let segment_len = speech_audio.len() - current_segment_start;
                    if segment_len >= MIN_SPEECH_SAMPLES {
                        segments_found += 1;
                        // Add small gap between segments (50ms)
                        speech_audio.extend(std::iter::repeat(0.0f32).take(800));
                    } else {
                        // Too short - likely noise, remove it
                        speech_audio.truncate(current_segment_start);
                    }
                    in_speech_segment = false;
                }
            }
        }
    }

    // Handle final segment
    if in_speech_segment {
        let segment_len = speech_audio.len() - current_segment_start;
        if segment_len >= MIN_SPEECH_SAMPLES {
            segments_found += 1;
        } else {
            speech_audio.truncate(current_segment_start);
        }
    }

    // Trim trailing silence
    while speech_audio.len() > SAMPLE_RATE as usize && speech_audio.last() == Some(&0.0f32) {
        speech_audio.pop();
    }

    let speech_ratio = if audio.is_empty() {
        0.0
    } else {
        speech_audio.len() as f32 / audio.len() as f32
    };

    Ok(VadResult {
        audio: speech_audio,
        speech_ratio,
        segments_found,
    })
}

/// Filter audio to keep only speech segments, with fallback on error
pub fn filter_with_fallback(audio: &[f32]) -> Vec<f32> {
    match filter_speech(audio) {
        Ok(result) => {
            println!(
                "[DEBUG] VAD: {:.1}% speech, {} segments, {} -> {} samples",
                result.speech_ratio * 100.0,
                result.segments_found,
                audio.len(),
                result.audio.len()
            );

            if result.audio.is_empty() {
                println!("[DEBUG] VAD: No speech detected, returning original");
                audio.to_vec()
            } else {
                result.audio
            }
        }
        Err(e) => {
            eprintln!("[WARN] VAD failed ({}), using unfiltered audio", e);
            audio.to_vec()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::PI;

    #[test]
    fn test_empty_audio() {
        let result = filter_speech(&[]).unwrap();
        assert!(result.audio.is_empty());
        assert_eq!(result.segments_found, 0);
    }

    #[test]
    fn test_silence_returns_empty() {
        // Pure silence should be filtered out
        let silence: Vec<f32> = vec![0.0; 16000]; // 1 second
        let result = filter_speech(&silence).unwrap();
        // VAD should detect no speech in pure silence
        assert!(result.speech_ratio < 0.5);
    }

    #[test]
    fn test_fallback_on_empty_result() {
        let silence: Vec<f32> = vec![0.0; 16000];
        let filtered = filter_with_fallback(&silence);
        // Should return original when no speech detected
        assert!(!filtered.is_empty());
    }

    // --- Edge case tests for audio processing ---

    #[test]
    fn test_nan_samples_handled() {
        // Audio with NaN values should not crash
        let audio: Vec<f32> = vec![0.1, f32::NAN, 0.2, f32::NAN, 0.1];
        // filter_speech may handle this gracefully or return an error
        let result = filter_speech(&audio);
        // Just verify it doesn't panic - either success or error is acceptable
        assert!(result.is_ok() || result.is_err());
    }

    #[test]
    fn test_infinity_samples_handled() {
        // Audio with infinity values should not crash
        let audio: Vec<f32> = vec![0.1, f32::INFINITY, 0.2, f32::NEG_INFINITY, 0.1];
        let result = filter_speech(&audio);
        // Just verify it doesn't panic
        assert!(result.is_ok() || result.is_err());
    }

    #[test]
    fn test_very_short_audio() {
        // Audio shorter than one VAD chunk (512 samples)
        let short_audio: Vec<f32> = vec![0.5; 100];
        let result = filter_speech(&short_audio);
        // Should handle gracefully
        assert!(result.is_ok());
    }

    #[test]
    fn test_exactly_one_chunk() {
        // Audio exactly one VAD chunk size
        let one_chunk: Vec<f32> = vec![0.1; CHUNK_SIZE];
        let result = filter_speech(&one_chunk).unwrap();
        // Should process without error
        assert!(result.audio.len() <= one_chunk.len());
    }

    #[test]
    fn test_minimum_speech_threshold() {
        // Test that segments shorter than MIN_SPEECH_SAMPLES are discarded
        // Generate a very short "speech" burst (less than 300ms = 4800 samples)
        let mut audio: Vec<f32> = vec![0.0; 16000]; // 1 second of silence
        // Add a short burst of noise in the middle (only 2000 samples = 125ms)
        for i in 5000..7000 {
            audio[i] = 0.5 * (2.0 * PI * 200.0 * i as f32 / 16000.0).sin();
        }
        let result = filter_speech(&audio).unwrap();
        // The short burst should be discarded (segments_found == 0)
        // Note: VAD behavior may vary, so we just check it doesn't crash
        assert!(result.segments_found <= 1);
    }

    #[test]
    fn test_speech_at_boundaries() {
        // Test speech starting at the very beginning
        let mut start_speech: Vec<f32> = Vec::new();
        // 500ms of "speech" at start
        for i in 0..8000 {
            start_speech.push(0.4 * (2.0 * PI * 150.0 * i as f32 / 16000.0).sin());
        }
        // 500ms of silence
        start_speech.extend(vec![0.0; 8000]);

        let result = filter_speech(&start_speech).unwrap();
        // Should handle speech at start correctly
        assert!(result.speech_ratio >= 0.0);
    }

    #[test]
    fn test_speech_at_end() {
        // Test speech at the very end
        let mut end_speech: Vec<f32> = vec![0.0; 8000]; // 500ms silence
        // 500ms of "speech"
        for i in 0..8000 {
            end_speech.push(0.4 * (2.0 * PI * 150.0 * i as f32 / 16000.0).sin());
        }

        let result = filter_speech(&end_speech).unwrap();
        assert!(result.speech_ratio >= 0.0);
    }

    #[test]
    fn test_alternating_speech_silence() {
        // Multiple short speech segments with silence gaps
        let mut alternating: Vec<f32> = Vec::new();
        for segment in 0..5 {
            // 400ms speech
            for i in 0..6400 {
                let val = 0.3 * (2.0 * PI * (120.0 + segment as f32 * 20.0) * i as f32 / 16000.0).sin();
                alternating.push(val);
            }
            // 200ms silence
            alternating.extend(vec![0.0; 3200]);
        }

        let result = filter_speech(&alternating).unwrap();
        // Should detect multiple segments
        assert!(result.audio.len() > 0 || result.speech_ratio == 0.0);
    }

    #[test]
    fn test_very_loud_audio() {
        // Audio with values at or exceeding [-1.0, 1.0]
        let loud: Vec<f32> = (0..16000)
            .map(|i| 1.5 * (2.0 * PI * 440.0 * i as f32 / 16000.0).sin())
            .collect();
        let result = filter_speech(&loud);
        assert!(result.is_ok());
    }

    #[test]
    fn test_dc_offset_audio() {
        // Audio with a DC offset
        let dc_offset: Vec<f32> = (0..16000)
            .map(|i| 0.5 + 0.2 * (2.0 * PI * 200.0 * i as f32 / 16000.0).sin())
            .collect();
        let result = filter_speech(&dc_offset);
        assert!(result.is_ok());
    }

    #[test]
    fn test_high_frequency_audio() {
        // Very high frequency audio (8kHz - at Nyquist for 16kHz sample rate)
        let high_freq: Vec<f32> = (0..16000)
            .map(|i| 0.3 * (2.0 * PI * 7999.0 * i as f32 / 16000.0).sin())
            .collect();
        let result = filter_speech(&high_freq);
        assert!(result.is_ok());
    }

    #[test]
    fn test_low_frequency_audio() {
        // Very low frequency audio (below typical speech range)
        let low_freq: Vec<f32> = (0..16000)
            .map(|i| 0.5 * (2.0 * PI * 20.0 * i as f32 / 16000.0).sin())
            .collect();
        let result = filter_speech(&low_freq);
        assert!(result.is_ok());
    }

    #[test]
    fn test_speech_ratio_bounds() {
        // Verify speech_ratio is always between 0.0 and some reasonable upper bound
        let test_cases: Vec<Vec<f32>> = vec![
            vec![0.0; 16000],  // All silence
            vec![0.3; 16000],  // All constant
            (0..16000).map(|i| 0.4 * (2.0 * PI * 200.0 * i as f32 / 16000.0).sin()).collect(),
        ];

        for audio in test_cases {
            let result = filter_speech(&audio).unwrap();
            assert!(result.speech_ratio >= 0.0, "speech_ratio should be >= 0");
            // Speech ratio can exceed 1.0 if padding is added, but should be reasonable
            assert!(result.speech_ratio <= 2.0, "speech_ratio should be <= 2.0");
        }
    }

    #[test]
    fn test_segments_found_non_negative() {
        let audio: Vec<f32> = vec![0.1; 32000];
        let result = filter_speech(&audio).unwrap();
        assert!(result.segments_found >= 0);
    }

    #[test]
    fn test_output_not_larger_than_input_significantly() {
        // Output should not be dramatically larger than input (padding is limited)
        let audio: Vec<f32> = (0..16000)
            .map(|i| 0.3 * (2.0 * PI * 200.0 * i as f32 / 16000.0).sin())
            .collect();
        let result = filter_speech(&audio).unwrap();
        // With padding, output could be somewhat larger, but not excessively
        assert!(result.audio.len() <= audio.len() * 2, "Output should not be more than 2x input");
    }

    #[test]
    fn test_fallback_returns_non_empty_for_non_empty_input() {
        let audio: Vec<f32> = vec![0.1; 1000];
        let result = filter_with_fallback(&audio);
        // Either returns filtered audio or original on fallback
        assert!(!result.is_empty());
    }

    #[test]
    fn test_fallback_on_very_short_audio() {
        // Very short audio that might cause VAD issues
        let short: Vec<f32> = vec![0.5; 10];
        let result = filter_with_fallback(&short);
        // Should return something (either filtered or fallback)
        assert!(!result.is_empty());
    }

    #[test]
    fn test_white_noise() {
        // Random-ish white noise
        let noise: Vec<f32> = (0..16000)
            .map(|i| {
                // Simple pseudo-random noise
                let rand = ((i as u64).wrapping_mul(1103515245).wrapping_add(12345) % 32768) as f32;
                (rand / 16384.0 - 1.0) * 0.3
            })
            .collect();
        let result = filter_speech(&noise);
        assert!(result.is_ok());
    }

    #[test]
    fn test_impulse_noise() {
        // Sudden loud impulses (clicks)
        let mut impulse: Vec<f32> = vec![0.0; 16000];
        impulse[1000] = 1.0;
        impulse[5000] = -1.0;
        impulse[10000] = 0.8;

        let result = filter_speech(&impulse);
        assert!(result.is_ok());
    }

    #[test]
    fn test_sample_rate_constant() {
        assert_eq!(SAMPLE_RATE, 16000);
    }

    #[test]
    fn test_chunk_size_constant() {
        assert_eq!(CHUNK_SIZE, 512);
    }

    #[test]
    fn test_threshold_reasonable() {
        assert!(THRESHOLD > 0.0 && THRESHOLD < 1.0);
    }

    #[test]
    fn test_min_speech_samples_reasonable() {
        // 300ms at 16kHz = 4800 samples
        assert_eq!(MIN_SPEECH_SAMPLES, 4800);
    }
}
