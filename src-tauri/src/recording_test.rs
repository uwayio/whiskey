//! Minimal test harness for the recording flow.
//!
//! Run with: cargo test --lib recording_test -- --nocapture
//! Or as example: cargo run --example recording_test

use anyhow::Result;
use std::sync::{Arc, Mutex as StdMutex};

/// Mock AudioRecorder that generates fake audio samples
pub struct MockAudioRecorder {
    samples: Vec<f32>,
    is_running: bool,
}

impl MockAudioRecorder {
    pub fn new() -> Result<Self> {
        Ok(Self {
            samples: Vec::new(),
            is_running: false,
        })
    }

    pub fn start(&mut self) -> Result<()> {
        self.is_running = true;
        // Generate some fake audio samples (sine wave at 440Hz)
        let sample_rate = 16000.0;
        let duration_secs = 0.5;
        let freq = 440.0;
        let num_samples = (sample_rate * duration_secs) as usize;

        self.samples = (0..num_samples)
            .map(|i| {
                let t = i as f32 / sample_rate;
                (2.0 * std::f32::consts::PI * freq * t).sin() * 0.5
            })
            .collect();

        println!("[MockRecorder] Started, generated {} samples", self.samples.len());
        Ok(())
    }

    pub fn stop(self) -> Result<Vec<f32>> {
        println!("[MockRecorder] Stopped, returning {} samples", self.samples.len());
        Ok(self.samples)
    }

    pub fn is_running(&self) -> bool {
        self.is_running
    }
}

/// Simplified AppState for testing (no Tauri dependencies)
pub struct TestAppState {
    pub is_recording: Arc<StdMutex<bool>>,
    pub audio_recorder: Arc<StdMutex<Option<MockAudioRecorder>>>,
}

impl Default for TestAppState {
    fn default() -> Self {
        Self {
            is_recording: Arc::new(StdMutex::new(false)),
            audio_recorder: Arc::new(StdMutex::new(None)),
        }
    }
}

/// Simulates the start_recording command logic
pub fn test_start_recording(state: &TestAppState) -> Result<(), String> {
    println!("[TEST] start_recording called");

    {
        let is_recording = state.is_recording.lock().map_err(|e| e.to_string())?;
        if *is_recording {
            println!("[TEST] Already recording, skipping");
            return Ok(());
        }
    }

    let mut recorder = MockAudioRecorder::new().map_err(|e| e.to_string())?;
    recorder.start().map_err(|e| e.to_string())?;

    {
        let mut audio_recorder = state.audio_recorder.lock().map_err(|e| e.to_string())?;
        *audio_recorder = Some(recorder);
        let mut is_recording = state.is_recording.lock().map_err(|e| e.to_string())?;
        *is_recording = true;
    }

    println!("[TEST] Recording started successfully");
    Ok(())
}

/// Simulates the stop_recording command logic, returns audio data
pub fn test_stop_recording(state: &TestAppState) -> Result<Vec<f32>, String> {
    println!("[TEST] stop_recording called");

    let audio_data = {
        let mut is_recording = state.is_recording.lock().map_err(|e| e.to_string())?;
        if !*is_recording {
            println!("[TEST] Not recording, skipping");
            return Ok(Vec::new());
        }

        let mut audio_recorder = state.audio_recorder.lock().map_err(|e| e.to_string())?;
        let recorder = audio_recorder.take().ok_or("No recorder found")?;
        *is_recording = false;

        recorder.stop().map_err(|e| e.to_string())?
    };

    println!("[TEST] Recording stopped, got {} samples", audio_data.len());
    Ok(audio_data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_recording_flow() {
        println!("\n=== Testing Recording Flow ===\n");

        let state = TestAppState::default();

        // Initial state: not recording
        assert!(!*state.is_recording.lock().unwrap(), "Should not be recording initially");
        assert!(state.audio_recorder.lock().unwrap().is_none(), "Recorder should be None initially");

        // Start recording
        test_start_recording(&state).expect("start_recording should succeed");

        assert!(*state.is_recording.lock().unwrap(), "Should be recording after start");
        assert!(state.audio_recorder.lock().unwrap().is_some(), "Recorder should exist after start");

        // Try to start again (should be no-op)
        test_start_recording(&state).expect("second start_recording should succeed (no-op)");

        // Stop recording
        let audio_data = test_stop_recording(&state).expect("stop_recording should succeed");

        assert!(!*state.is_recording.lock().unwrap(), "Should not be recording after stop");
        assert!(state.audio_recorder.lock().unwrap().is_none(), "Recorder should be None after stop");
        assert!(!audio_data.is_empty(), "Should have captured audio samples");

        println!("\n=== Recording Flow Test PASSED ===");
        println!("Captured {} audio samples", audio_data.len());
        println!("Sample range: [{:.4}, {:.4}]",
            audio_data.iter().cloned().fold(f32::INFINITY, f32::min),
            audio_data.iter().cloned().fold(f32::NEG_INFINITY, f32::max)
        );
    }

    #[test]
    fn test_stop_without_start() {
        println!("\n=== Testing Stop Without Start ===\n");

        let state = TestAppState::default();

        // Stop without starting should return empty
        let audio_data = test_stop_recording(&state).expect("stop without start should not error");
        assert!(audio_data.is_empty(), "Should return empty when not recording");

        println!("\n=== Stop Without Start Test PASSED ===");
    }

    #[test]
    fn test_double_stop() {
        println!("\n=== Testing Double Stop ===\n");

        let state = TestAppState::default();

        test_start_recording(&state).expect("start should succeed");

        let first_stop = test_stop_recording(&state).expect("first stop should succeed");
        assert!(!first_stop.is_empty(), "First stop should return audio");

        let second_stop = test_stop_recording(&state).expect("second stop should succeed");
        assert!(second_stop.is_empty(), "Second stop should return empty");

        println!("\n=== Double Stop Test PASSED ===");
    }
}

/// Run this as a standalone binary for manual testing
pub fn run_manual_test() {
    println!("=== Manual Recording Flow Test ===\n");

    let state = TestAppState::default();

    println!("1. Starting recording...");
    if let Err(e) = test_start_recording(&state) {
        println!("   FAILED: {}", e);
        return;
    }
    println!("   is_recording = {}", *state.is_recording.lock().unwrap());

    println!("\n2. Simulating recording duration...");
    std::thread::sleep(std::time::Duration::from_millis(100));

    println!("\n3. Stopping recording...");
    match test_stop_recording(&state) {
        Ok(samples) => {
            println!("   Got {} audio samples", samples.len());
            println!("   is_recording = {}", *state.is_recording.lock().unwrap());

            if samples.is_empty() {
                println!("\n   WARNING: No audio samples captured!");
            } else {
                println!("\n   SUCCESS: Audio capture working correctly");
            }
        }
        Err(e) => println!("   FAILED: {}", e),
    }
}
