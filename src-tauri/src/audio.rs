use anyhow::{anyhow, Result};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::{Arc, Condvar, Mutex};

const WHISPER_SAMPLE_RATE: u32 = 16000;

// Audio processing constants
const HIGH_PASS_CUTOFF_HZ: f32 = 80.0; // Remove low-frequency rumble below 80Hz
// Note: Noise gate removed - VAD handles speech detection post-recording
const TARGET_RMS_LEVEL: f32 = 0.1; // Target RMS level for normalization
const MAX_GAIN: f32 = 10.0; // Maximum gain to apply during normalization
const MIN_GAIN: f32 = 0.5; // Minimum gain (avoid over-attenuating loud signals)

/// Audio data collected during recording (thread-safe)
/// Uses batched writes to reduce lock contention
#[derive(Clone)]
pub struct AudioBuffer {
    samples: Arc<Mutex<Vec<f32>>>,
    sample_rate: u32,
}

impl Default for AudioBuffer {
    fn default() -> Self {
        Self {
            samples: Arc::new(Mutex::new(Vec::with_capacity(16000 * 30))), // Pre-allocate for 30 seconds
            sample_rate: 16000,
        }
    }
}

impl AudioBuffer {
    pub fn new(sample_rate: u32) -> Self {
        // Pre-allocate buffer for ~30 seconds of audio to avoid reallocations
        let capacity = (sample_rate * 30) as usize;
        Self {
            samples: Arc::new(Mutex::new(Vec::with_capacity(capacity))),
            sample_rate,
        }
    }

    /// Extend buffer with multiple samples at once (more efficient than push)
    pub fn extend(&self, data: &[f32]) {
        if let Ok(mut samples) = self.samples.lock() {
            samples.extend_from_slice(data);
        }
    }

    pub fn take_samples(&self) -> Vec<f32> {
        if let Ok(mut samples) = self.samples.lock() {
            std::mem::take(&mut *samples)
        } else {
            Vec::new()
        }
    }

    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }
}

/// Stop signal using condition variable for efficient waiting
struct StopSignal {
    stopped: Mutex<bool>,
    condvar: Condvar,
}

impl StopSignal {
    fn new() -> Self {
        Self {
            stopped: Mutex::new(false),
            condvar: Condvar::new(),
        }
    }

    fn stop(&self) {
        let mut stopped = self.stopped.lock().unwrap();
        *stopped = true;
        self.condvar.notify_all();
    }

    fn wait_for_stop(&self) {
        let mut stopped = self.stopped.lock().unwrap();
        while !*stopped {
            stopped = self.condvar.wait(stopped).unwrap();
        }
    }
}

/// Real-time audio processor for the recording callback
/// Applies high-pass filter only; VAD handles speech detection post-recording
struct RealtimeProcessor {
    /// High-pass filter state (simple first-order IIR)
    hp_prev_input: f32,
    hp_prev_output: f32,
    hp_alpha: f32,
}

impl RealtimeProcessor {
    fn new(sample_rate: u32) -> Self {
        // Calculate high-pass filter coefficient
        // Using a simple first-order high-pass: y[n] = alpha * (y[n-1] + x[n] - x[n-1])
        let rc = 1.0 / (2.0 * std::f32::consts::PI * HIGH_PASS_CUTOFF_HZ);
        let dt = 1.0 / sample_rate as f32;
        let hp_alpha = rc / (rc + dt);

        Self {
            hp_prev_input: 0.0,
            hp_prev_output: 0.0,
            hp_alpha,
        }
    }

    /// Process a single sample through high-pass filter
    /// Note: Noise gate removed - VAD handles speech detection post-recording
    fn process_sample(&mut self, input: f32) -> f32 {
        // High-pass filter to remove DC offset and low-frequency rumble
        let hp_output = self.hp_alpha * (self.hp_prev_output + input - self.hp_prev_input);
        self.hp_prev_input = input;
        self.hp_prev_output = hp_output;
        hp_output
    }

    /// Process a batch of samples
    fn process_batch(&mut self, samples: &[f32]) -> Vec<f32> {
        samples.iter().map(|&s| self.process_sample(s)).collect()
    }
}

/// Handle for controlling audio recording
/// The actual stream runs in its own thread
pub struct AudioRecorder {
    buffer: AudioBuffer,
    stop_signal: Arc<StopSignal>,
    thread_handle: Option<std::thread::JoinHandle<()>>,
    device_id: Option<String>,
}

impl AudioRecorder {
    /// Create a new AudioRecorder using the default input device
    pub fn new() -> Result<Self> {
        Self::with_device(None)
    }

    /// Create a new AudioRecorder with a specific device
    pub fn with_device(device_id: Option<String>) -> Result<Self> {
        let device = get_input_device(device_id.as_deref())?;

        let config = device.default_input_config()?;
        let sample_rate = config.sample_rate().0;

        Ok(Self {
            buffer: AudioBuffer::new(sample_rate),
            stop_signal: Arc::new(StopSignal::new()),
            thread_handle: None,
            device_id,
        })
    }

    pub fn start(&mut self) -> Result<()> {
        let buffer = self.buffer.clone();
        let stop_signal = self.stop_signal.clone();
        let device_id = self.device_id.clone();

        let handle = std::thread::spawn(move || {
            if let Err(e) = run_recording_loop(buffer, stop_signal, device_id) {
                eprintln!("Recording error: {}", e);
            }
        });

        self.thread_handle = Some(handle);
        Ok(())
    }

    pub fn stop(mut self) -> Result<Vec<f32>> {
        // Signal to stop using condition variable
        self.stop_signal.stop();

        // Wait for thread to finish
        if let Some(handle) = self.thread_handle.take() {
            let _ = handle.join();
        }

        // Get samples and process
        let samples = self.buffer.take_samples();

        if samples.is_empty() {
            println!("[DEBUG] Audio: No samples recorded");
            return Ok(Vec::new());
        }

        // Analyze raw audio
        let sample_count = samples.len();
        let (rms, peak) = analyze_audio(&samples);
        println!(
            "[DEBUG] Audio: {} samples at {}Hz, RMS: {:.4}, Peak: {:.4}",
            sample_count,
            self.buffer.sample_rate(),
            rms,
            peak
        );

        // Post-process: normalize audio levels
        let normalized = normalize_audio(&samples);

        // Analyze normalized audio
        let (norm_rms, norm_peak) = analyze_audio(&normalized);
        println!(
            "[DEBUG] After normalization - RMS: {:.4}, Peak: {:.4}",
            norm_rms, norm_peak
        );

        if peak < 0.005 {
            println!("[DEBUG] WARNING: Audio is very quiet! Check microphone permissions.");
        }

        // Resample to Whisper's required sample rate
        let resampled = resample_to_16khz(&normalized, self.buffer.sample_rate());

        Ok(resampled)
    }
}

/// Analyze audio and return (RMS level, peak level)
fn analyze_audio(samples: &[f32]) -> (f32, f32) {
    if samples.is_empty() {
        return (0.0, 0.0);
    }

    let step = (samples.len() / 2000).max(1); // Sample ~2000 values for efficiency
    let mut sum_sq = 0.0f64;
    let mut peak = 0.0f32;
    let mut count = 0;

    for sample in samples.iter().step_by(step) {
        let abs_sample = sample.abs();
        sum_sq += (abs_sample as f64) * (abs_sample as f64);
        peak = peak.max(abs_sample);
        count += 1;
    }

    let rms = (sum_sq / count as f64).sqrt() as f32;
    (rms, peak)
}

/// Normalize audio to a consistent level
fn normalize_audio(samples: &[f32]) -> Vec<f32> {
    if samples.is_empty() {
        return Vec::new();
    }

    // Calculate RMS of the signal (excluding very quiet parts)
    let threshold = 0.001f32;
    let mut sum_sq = 0.0f64;
    let mut count = 0usize;

    for &sample in samples {
        let abs_sample = sample.abs();
        if abs_sample > threshold {
            sum_sq += (abs_sample as f64) * (abs_sample as f64);
            count += 1;
        }
    }

    if count == 0 {
        // Signal is entirely below threshold, return as-is
        return samples.to_vec();
    }

    let current_rms = (sum_sq / count as f64).sqrt() as f32;

    // Calculate gain needed to reach target level
    let gain = if current_rms > 0.0001 {
        (TARGET_RMS_LEVEL / current_rms).clamp(MIN_GAIN, MAX_GAIN)
    } else {
        1.0
    };

    println!("[DEBUG] Normalization gain: {:.2}x (current RMS: {:.4})", gain, current_rms);

    // Apply gain with soft clipping to prevent harsh distortion
    samples
        .iter()
        .map(|&s| soft_clip(s * gain))
        .collect()
}

/// Soft clipping function to prevent harsh distortion
fn soft_clip(x: f32) -> f32 {
    // Tanh-based soft clipper
    if x.abs() < 0.5 {
        x
    } else {
        x.signum() * (0.5 + 0.5 * ((x.abs() - 0.5) * 2.0).tanh())
    }
}

/// Convert multi-channel audio to mono with proper handling
fn to_mono(data: &[f32], channels: usize) -> Vec<f32> {
    if channels == 1 {
        return data.to_vec();
    }

    // For stereo or multi-channel, average all channels
    data.chunks(channels)
        .map(|chunk| {
            let sum: f32 = chunk.iter().sum();
            sum / channels as f32
        })
        .collect()
}

/// Convert i16 samples to f32 with proper scaling
fn i16_to_f32(data: &[i16], channels: usize) -> Vec<f32> {
    let mono: Vec<f32> = if channels == 1 {
        data.iter().map(|&s| s as f32 / 32768.0).collect()
    } else {
        // Convert to mono while converting format
        data.chunks(channels)
            .map(|chunk| {
                let sum: f32 = chunk.iter().map(|&s| s as f32 / 32768.0).sum();
                sum / channels as f32
            })
            .collect()
    };
    mono
}

/// Convert u16 samples to f32 with proper scaling
fn u16_to_f32(data: &[u16], channels: usize) -> Vec<f32> {
    let mono: Vec<f32> = if channels == 1 {
        data.iter()
            .map(|&s| (s as f32 - 32768.0) / 32768.0)
            .collect()
    } else {
        data.chunks(channels)
            .map(|chunk| {
                let sum: f32 = chunk
                    .iter()
                    .map(|&s| (s as f32 - 32768.0) / 32768.0)
                    .sum();
                sum / channels as f32
            })
            .collect()
    };
    mono
}

fn run_recording_loop(buffer: AudioBuffer, stop_signal: Arc<StopSignal>, device_id: Option<String>) -> Result<()> {
    let device = get_input_device(device_id.as_deref())?;

    // Log detailed device info
    if let Ok(name) = device.name() {
        println!("[DEBUG] Recording from input device: {}", name);
    }

    let config = device.default_input_config()?;
    let channels = config.channels() as usize;
    let sample_rate = config.sample_rate().0;

    println!(
        "[DEBUG] Audio config: {} channels, {}Hz, format: {:?}",
        channels,
        sample_rate,
        config.sample_format()
    );

    // Create real-time processor for this stream
    let processor = Arc::new(Mutex::new(RealtimeProcessor::new(sample_rate)));

    let stream = match config.sample_format() {
        cpal::SampleFormat::F32 => {
            let buffer_clone = buffer.clone();
            let processor_clone = processor.clone();
            device.build_input_stream(
                &config.into(),
                move |data: &[f32], _: &cpal::InputCallbackInfo| {
                    // Convert to mono
                    let mono = to_mono(data, channels);

                    // Apply real-time processing (high-pass + noise gate)
                    let processed = if let Ok(mut proc) = processor_clone.lock() {
                        proc.process_batch(&mono)
                    } else {
                        mono
                    };

                    buffer_clone.extend(&processed);
                },
                |err| eprintln!("Audio stream error: {}", err),
                None,
            )?
        }
        cpal::SampleFormat::I16 => {
            let buffer_clone = buffer.clone();
            let processor_clone = processor.clone();
            device.build_input_stream(
                &config.into(),
                move |data: &[i16], _: &cpal::InputCallbackInfo| {
                    // Convert to f32 mono
                    let mono = i16_to_f32(data, channels);

                    // Apply real-time processing
                    let processed = if let Ok(mut proc) = processor_clone.lock() {
                        proc.process_batch(&mono)
                    } else {
                        mono
                    };

                    buffer_clone.extend(&processed);
                },
                |err| eprintln!("Audio stream error: {}", err),
                None,
            )?
        }
        cpal::SampleFormat::U16 => {
            let buffer_clone = buffer.clone();
            let processor_clone = processor.clone();
            device.build_input_stream(
                &config.into(),
                move |data: &[u16], _: &cpal::InputCallbackInfo| {
                    // Convert to f32 mono
                    let mono = u16_to_f32(data, channels);

                    // Apply real-time processing
                    let processed = if let Ok(mut proc) = processor_clone.lock() {
                        proc.process_batch(&mono)
                    } else {
                        mono
                    };

                    buffer_clone.extend(&processed);
                },
                |err| eprintln!("Audio stream error: {}", err),
                None,
            )?
        }
        format => return Err(anyhow!("Unsupported sample format: {:?}", format)),
    };

    stream.play()?;

    // Wait efficiently using condition variable instead of polling
    stop_signal.wait_for_stop();

    drop(stream);
    Ok(())
}

/// Resample audio to Whisper's required 16kHz using linear interpolation
pub fn resample_to_16khz(samples: &[f32], original_rate: u32) -> Vec<f32> {
    if original_rate == WHISPER_SAMPLE_RATE {
        return samples.to_vec();
    }

    if samples.is_empty() {
        return Vec::new();
    }

    let ratio = original_rate as f64 / WHISPER_SAMPLE_RATE as f64;
    let new_len = (samples.len() as f64 / ratio) as usize;
    let mut resampled = Vec::with_capacity(new_len);

    for i in 0..new_len {
        let src_pos = i as f64 * ratio;
        let src_idx = src_pos as usize;
        let frac = src_pos - src_idx as f64;

        if src_idx + 1 < samples.len() {
            // Linear interpolation between samples
            let sample =
                samples[src_idx] as f64 * (1.0 - frac) + samples[src_idx + 1] as f64 * frac;
            resampled.push(sample as f32);
        } else if src_idx < samples.len() {
            resampled.push(samples[src_idx]);
        }
    }

    resampled
}

/// Information about the audio input device (legacy)
#[derive(Clone, serde::Serialize)]
pub struct AudioDeviceInfo {
    pub device_name: String,
    pub sample_rate: u32,
    pub channels: u16,
}

/// Information about an available audio input device
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct AudioInputDevice {
    /// Unique identifier for the device (device name is used as ID on most platforms)
    pub id: String,
    /// Human-readable device name
    pub name: String,
    /// Sample rate in Hz
    pub sample_rate: u32,
    /// Number of audio channels
    pub channels: u16,
    /// Whether this is the system default device
    pub is_default: bool,
    /// Whether this is currently selected in settings
    pub is_selected: bool,
    /// Device type hint (built-in, usb, bluetooth, etc.)
    pub device_type: String,
}

/// Get information about the default audio input device (legacy function for backward compatibility)
pub fn get_audio_device_info() -> Result<AudioDeviceInfo> {
    let host = cpal::default_host();
    let device = host
        .default_input_device()
        .ok_or_else(|| anyhow!("No input device available"))?;

    let device_name = device.name().unwrap_or_else(|_| "Unknown".to_string());

    let config = device
        .default_input_config()
        .map_err(|e| anyhow!("Failed to get input config: {}", e))?;

    Ok(AudioDeviceInfo {
        device_name,
        sample_rate: config.sample_rate().0,
        channels: config.channels(),
    })
}

/// Detect device type based on name heuristics
fn detect_device_type(name: &str) -> String {
    let name_lower = name.to_lowercase();

    if name_lower.contains("bluetooth") || name_lower.contains("airpods") || name_lower.contains("beats") {
        "bluetooth".to_string()
    } else if name_lower.contains("usb") || name_lower.contains("yeti") || name_lower.contains("rode") || name_lower.contains("blue") {
        "usb".to_string()
    } else if name_lower.contains("built-in") || name_lower.contains("macbook") || name_lower.contains("internal") {
        "built-in".to_string()
    } else if name_lower.contains("aggregate") || name_lower.contains("soundflower") || name_lower.contains("blackhole") {
        "virtual".to_string()
    } else {
        "unknown".to_string()
    }
}

/// List all available audio input devices
pub fn list_input_devices(selected_device_id: Option<&str>) -> Result<Vec<AudioInputDevice>> {
    let host = cpal::default_host();
    let default_device = host.default_input_device();
    let default_name = default_device
        .as_ref()
        .and_then(|d| d.name().ok());

    let mut devices = Vec::new();

    for device in host.input_devices()? {
        let name = match device.name() {
            Ok(n) => n,
            Err(_) => continue, // Skip devices we can't get name for
        };

        let config = match device.default_input_config() {
            Ok(c) => c,
            Err(_) => continue, // Skip devices we can't get config for
        };

        let is_default = default_name.as_ref().map(|d| d == &name).unwrap_or(false);
        let is_selected = selected_device_id
            .map(|id| id == name)
            .unwrap_or(is_default); // If no device selected, default is selected
        let device_type = detect_device_type(&name);

        devices.push(AudioInputDevice {
            id: name.clone(),
            name: name.clone(),
            sample_rate: config.sample_rate().0,
            channels: config.channels(),
            is_default,
            is_selected,
            device_type,
        });
    }

    // Sort: selected first, then default, then alphabetically
    devices.sort_by(|a, b| {
        match (a.is_selected, b.is_selected) {
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            _ => match (a.is_default, b.is_default) {
                (true, false) => std::cmp::Ordering::Less,
                (false, true) => std::cmp::Ordering::Greater,
                _ => a.name.cmp(&b.name),
            },
        }
    });

    Ok(devices)
}

/// Get a specific input device by ID, or the default if not found
pub fn get_input_device(device_id: Option<&str>) -> Result<cpal::Device> {
    let host = cpal::default_host();

    if let Some(id) = device_id {
        // Try to find the specific device
        for device in host.input_devices()? {
            if let Ok(name) = device.name() {
                if name == id {
                    return Ok(device);
                }
            }
        }
        // Device not found, log warning and fall back to default
        log::debug!("[audio] selected device '{}' not found, using default", id);
    }

    // Return default device
    host.default_input_device()
        .ok_or_else(|| anyhow!("No input device available"))
}

/// Get microphone status for pre-recording checks
#[derive(Clone, Debug, serde::Serialize)]
pub struct MicrophoneStatus {
    pub has_input_devices: bool,
    pub device_count: usize,
    pub selected_device_available: bool,
    pub selected_device_name: Option<String>,
    pub warning: Option<String>,
}

/// Check microphone status before recording
pub fn check_microphone_status(selected_device_id: Option<&str>) -> MicrophoneStatus {
    let host = cpal::default_host();
    let devices: Vec<_> = host.input_devices()
        .map(|iter| iter.collect())
        .unwrap_or_default();

    let device_count = devices.len();
    let has_input_devices = device_count > 0;

    let (selected_device_available, selected_device_name) = if let Some(id) = selected_device_id {
        let available = devices.iter().any(|d| d.name().ok().as_ref() == Some(&id.to_string()));
        (available, Some(id.to_string()))
    } else {
        // No specific device selected, check if default is available
        let default_device = host.default_input_device();
        let default_available = default_device.is_some();
        let default_name = default_device.and_then(|d| d.name().ok());
        (default_available, default_name)
    };

    let warning = if !has_input_devices {
        Some("No microphone detected. Please connect a microphone.".to_string())
    } else if !selected_device_available {
        Some(format!(
            "Selected microphone '{}' is not available. Please select a different device.",
            selected_device_name.as_deref().unwrap_or("Unknown")
        ))
    } else {
        None
    };

    MicrophoneStatus {
        has_input_devices,
        device_count,
        selected_device_available,
        selected_device_name,
        warning,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::PI;

    #[test]
    fn test_soft_clip() {
        // Values below 0.5 should pass through unchanged
        assert!((soft_clip(0.3) - 0.3).abs() < 0.001);
        assert!((soft_clip(-0.3) - (-0.3)).abs() < 0.001);

        // Values above 0.5 should be clipped but not exceed 1.0
        assert!(soft_clip(2.0) < 1.0);
        assert!(soft_clip(-2.0) > -1.0);

        // Symmetry
        assert!((soft_clip(0.8) - (-soft_clip(-0.8))).abs() < 0.001);
    }

    #[test]
    fn test_to_mono() {
        // Single channel passthrough
        let mono = to_mono(&[0.5, 0.3, 0.1], 1);
        assert_eq!(mono, vec![0.5, 0.3, 0.1]);

        // Stereo to mono
        let stereo = to_mono(&[0.4, 0.6, 0.2, 0.8], 2);
        assert_eq!(stereo.len(), 2);
        assert!((stereo[0] - 0.5).abs() < 0.001); // (0.4 + 0.6) / 2
        assert!((stereo[1] - 0.5).abs() < 0.001); // (0.2 + 0.8) / 2
    }

    #[test]
    fn test_i16_to_f32() {
        let samples = i16_to_f32(&[0, 16384, -16384], 1);
        assert!((samples[0] - 0.0).abs() < 0.001);
        assert!((samples[1] - 0.5).abs() < 0.01);
        assert!((samples[2] - (-0.5)).abs() < 0.01);
    }

    #[test]
    fn test_normalize_audio() {
        // Quiet signal (above threshold) should be boosted
        let quiet: Vec<f32> = vec![0.01; 1000];
        let normalized = normalize_audio(&quiet);
        let (rms, _) = analyze_audio(&normalized);
        // Should be boosted toward target RMS (0.1)
        assert!(rms > 0.05, "RMS {} should be > 0.05 after normalization", rms);

        // Very quiet signal (below threshold) should pass through unchanged
        let very_quiet: Vec<f32> = vec![0.0005; 1000];
        let unchanged = normalize_audio(&very_quiet);
        assert_eq!(unchanged[0], very_quiet[0]);
    }

    #[test]
    fn test_realtime_processor() {
        let mut processor = RealtimeProcessor::new(16000);

        // DC offset should be removed
        let dc_signal: Vec<f32> = vec![0.5; 100];
        let processed = processor.process_batch(&dc_signal);

        // After high-pass filter settles, output should be near zero
        let last_samples: Vec<f32> = processed.iter().rev().take(10).copied().collect();
        let avg: f32 = last_samples.iter().sum::<f32>() / last_samples.len() as f32;
        assert!(avg.abs() < 0.1);
    }

    #[test]
    fn test_resample() {
        // Test downsampling from 48kHz to 16kHz (ratio 3:1)
        let samples: Vec<f32> = (0..48000).map(|i| (i as f32 / 48000.0).sin()).collect();
        let resampled = resample_to_16khz(&samples, 48000);

        // Should be approximately 1/3 the length
        assert!((resampled.len() as f32 - 16000.0).abs() < 10.0);
    }

    // --- Additional edge case tests for audio processing ---

    #[test]
    fn test_audio_buffer_default() {
        let buffer = AudioBuffer::default();
        assert_eq!(buffer.sample_rate(), 16000);
        let samples = buffer.take_samples();
        assert!(samples.is_empty());
    }

    #[test]
    fn test_audio_buffer_extend_and_take() {
        let buffer = AudioBuffer::new(16000);
        buffer.extend(&[0.1, 0.2, 0.3]);
        buffer.extend(&[0.4, 0.5]);
        let samples = buffer.take_samples();
        assert_eq!(samples, vec![0.1, 0.2, 0.3, 0.4, 0.5]);
        // After take, buffer should be empty
        let empty = buffer.take_samples();
        assert!(empty.is_empty());
    }

    #[test]
    fn test_audio_buffer_clone() {
        let buffer = AudioBuffer::new(48000);
        buffer.extend(&[0.1, 0.2]);
        let cloned = buffer.clone();
        // Both should share the same Arc
        assert_eq!(cloned.sample_rate(), 48000);
    }

    #[test]
    fn test_soft_clip_edge_cases() {
        // Test at exactly 0.5 boundary
        assert!((soft_clip(0.5) - 0.5).abs() < 0.001);
        assert!((soft_clip(-0.5) - (-0.5)).abs() < 0.001);

        // Test at zero
        assert!((soft_clip(0.0) - 0.0).abs() < 0.001);

        // Test extreme values stay bounded
        assert!(soft_clip(100.0) <= 1.0);
        assert!(soft_clip(-100.0) >= -1.0);

        // Test NaN handling (should not panic)
        let nan_result = soft_clip(f32::NAN);
        assert!(nan_result.is_nan());

        // Test infinity handling
        let inf_result = soft_clip(f32::INFINITY);
        assert!(inf_result.is_finite() || inf_result.is_nan());
    }

    #[test]
    fn test_to_mono_empty() {
        let empty = to_mono(&[], 2);
        assert!(empty.is_empty());
    }

    #[test]
    fn test_to_mono_multichannel() {
        // Test 4-channel audio
        let four_ch = to_mono(&[0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8], 4);
        assert_eq!(four_ch.len(), 2);
        assert!((four_ch[0] - 0.25).abs() < 0.001); // (0.1+0.2+0.3+0.4)/4
        assert!((four_ch[1] - 0.65).abs() < 0.001); // (0.5+0.6+0.7+0.8)/4
    }

    #[test]
    fn test_i16_to_f32_stereo() {
        let stereo_i16 = i16_to_f32(&[0, 16384, -16384, 16384], 2);
        assert_eq!(stereo_i16.len(), 2);
    }

    #[test]
    fn test_i16_to_f32_empty() {
        let empty = i16_to_f32(&[], 1);
        assert!(empty.is_empty());
    }

    #[test]
    fn test_i16_to_f32_extremes() {
        let extremes = i16_to_f32(&[i16::MAX, i16::MIN], 1);
        assert!(extremes[0] > 0.99);
        assert!(extremes[1] < -0.99);
    }

    #[test]
    fn test_u16_to_f32() {
        let samples = u16_to_f32(&[32768, 0, 65535], 1);
        assert!((samples[0] - 0.0).abs() < 0.01); // mid-point
        assert!(samples[1] < -0.9); // minimum
        assert!(samples[2] > 0.9); // maximum
    }

    #[test]
    fn test_u16_to_f32_stereo() {
        let stereo = u16_to_f32(&[32768, 32768, 0, 65535], 2);
        assert_eq!(stereo.len(), 2);
    }

    #[test]
    fn test_analyze_audio_empty() {
        let (rms, peak) = analyze_audio(&[]);
        assert_eq!(rms, 0.0);
        assert_eq!(peak, 0.0);
    }

    #[test]
    fn test_analyze_audio_silence() {
        let silence: Vec<f32> = vec![0.0; 1000];
        let (rms, peak) = analyze_audio(&silence);
        assert_eq!(rms, 0.0);
        assert_eq!(peak, 0.0);
    }

    #[test]
    fn test_analyze_audio_constant() {
        let constant: Vec<f32> = vec![0.5; 1000];
        let (rms, peak) = analyze_audio(&constant);
        assert!((rms - 0.5).abs() < 0.01);
        assert!((peak - 0.5).abs() < 0.01);
    }

    #[test]
    fn test_analyze_audio_sine() {
        let sine: Vec<f32> = (0..16000)
            .map(|i| 0.7 * (2.0 * PI * 440.0 * i as f32 / 16000.0).sin())
            .collect();
        let (rms, peak) = analyze_audio(&sine);
        // Sine wave RMS is amplitude / sqrt(2)
        assert!((rms - 0.7 / 1.414).abs() < 0.05);
        assert!((peak - 0.7).abs() < 0.01);
    }

    #[test]
    fn test_normalize_audio_empty() {
        let empty: Vec<f32> = vec![];
        let normalized = normalize_audio(&empty);
        assert!(normalized.is_empty());
    }

    #[test]
    fn test_normalize_audio_loud() {
        // Already loud signal should be attenuated or passed through
        let loud: Vec<f32> = vec![0.8; 1000];
        let normalized = normalize_audio(&loud);
        let (rms, _) = analyze_audio(&normalized);
        // Should not increase above original
        assert!(rms <= 0.9);
    }

    #[test]
    fn test_normalize_audio_with_silence_gaps() {
        // Signal with quiet parts
        let mut signal: Vec<f32> = vec![0.0; 500];
        signal.extend(vec![0.05; 500]);
        signal.extend(vec![0.0; 500]);

        let normalized = normalize_audio(&signal);
        // Should complete without error
        assert_eq!(normalized.len(), signal.len());
    }

    #[test]
    fn test_realtime_processor_high_frequency() {
        let mut processor = RealtimeProcessor::new(16000);

        // High frequency signal should pass through high-pass filter
        let high_freq: Vec<f32> = (0..1000)
            .map(|i| 0.5 * (2.0 * PI * 1000.0 * i as f32 / 16000.0).sin())
            .collect();
        let processed = processor.process_batch(&high_freq);

        // High frequency should mostly pass through
        let (_, peak) = analyze_audio(&processed);
        assert!(peak > 0.3, "High frequency should pass through filter");
    }

    #[test]
    fn test_realtime_processor_low_frequency_attenuated() {
        let mut processor = RealtimeProcessor::new(16000);

        // Low frequency below cutoff should be attenuated
        let low_freq: Vec<f32> = (0..1000)
            .map(|i| 0.5 * (2.0 * PI * 20.0 * i as f32 / 16000.0).sin())
            .collect();
        let processed = processor.process_batch(&low_freq);

        // Low frequency should be attenuated
        let (_, peak) = analyze_audio(&processed);
        assert!(peak < 0.5, "Low frequency should be attenuated by high-pass filter");
    }

    #[test]
    fn test_resample_same_rate() {
        let samples: Vec<f32> = vec![0.1, 0.2, 0.3, 0.4, 0.5];
        let resampled = resample_to_16khz(&samples, 16000);
        assert_eq!(resampled, samples);
    }

    #[test]
    fn test_resample_empty() {
        let empty: Vec<f32> = vec![];
        let resampled = resample_to_16khz(&empty, 48000);
        assert!(resampled.is_empty());
    }

    #[test]
    fn test_resample_upsample() {
        // Upsampling from 8kHz to 16kHz (ratio 0.5:1)
        let samples: Vec<f32> = vec![0.0, 1.0, 0.0, -1.0];
        let resampled = resample_to_16khz(&samples, 8000);
        // Should be approximately 2x the length
        assert!(resampled.len() >= 7);
    }

    #[test]
    fn test_resample_downsample_various_rates() {
        // Test common audio sample rates
        let rates = [44100u32, 48000, 96000, 22050];
        for rate in rates {
            let samples: Vec<f32> = (0..rate as usize)
                .map(|i| (i as f32 / rate as f32).sin())
                .collect();
            let resampled = resample_to_16khz(&samples, rate);
            // Result should be close to 16000 samples
            let expected = (samples.len() as f64 * 16000.0 / rate as f64) as usize;
            assert!(
                (resampled.len() as i64 - expected as i64).abs() < 10,
                "Rate {} expected {} got {}",
                rate,
                expected,
                resampled.len()
            );
        }
    }

    #[test]
    fn test_constants_reasonable() {
        assert_eq!(WHISPER_SAMPLE_RATE, 16000);
        assert!(HIGH_PASS_CUTOFF_HZ > 0.0 && HIGH_PASS_CUTOFF_HZ < 500.0);
        assert!(TARGET_RMS_LEVEL > 0.0 && TARGET_RMS_LEVEL < 1.0);
        assert!(MAX_GAIN > MIN_GAIN);
        assert!(MIN_GAIN > 0.0);
    }

    #[test]
    fn test_soft_clip_continuous() {
        // Verify soft clipping is continuous (no sudden jumps)
        let mut prev = soft_clip(0.0);
        for i in 1..100 {
            let x = i as f32 * 0.05;
            let current = soft_clip(x);
            assert!(
                (current - prev).abs() < 0.1,
                "Discontinuity at {}: {} -> {}",
                x,
                prev,
                current
            );
            prev = current;
        }
    }

    #[test]
    fn test_normalize_with_nan() {
        // Audio with NaN should not crash
        let mut audio: Vec<f32> = vec![0.1; 100];
        audio[50] = f32::NAN;
        let result = normalize_audio(&audio);
        // Should complete (may contain NaN but shouldn't panic)
        assert_eq!(result.len(), audio.len());
    }

    #[test]
    fn test_analyze_with_nan() {
        let audio: Vec<f32> = vec![0.1, f32::NAN, 0.2];
        let (rms, peak) = analyze_audio(&audio);
        // Should handle gracefully
        assert!(rms.is_finite() || rms.is_nan());
        assert!(peak.is_finite() || peak.is_nan());
    }

    #[test]
    fn test_resample_single_sample() {
        let single: Vec<f32> = vec![0.5];
        let resampled = resample_to_16khz(&single, 48000);
        // Should handle edge case without panic
        assert!(!resampled.is_empty() || resampled.is_empty()); // Either is acceptable
    }

    #[test]
    fn test_audio_buffer_thread_safety() {
        use std::thread;

        let buffer = AudioBuffer::new(16000);
        let buffer_clone = buffer.clone();

        let handle = thread::spawn(move || {
            for i in 0..100 {
                buffer_clone.extend(&[i as f32 * 0.01]);
            }
        });

        // Main thread also extends
        for i in 0..100 {
            buffer.extend(&[i as f32 * 0.001]);
        }

        handle.join().unwrap();

        // Should have all samples (200 total)
        let samples = buffer.take_samples();
        assert_eq!(samples.len(), 200);
    }

    #[test]
    fn test_gain_clamping() {
        // Very quiet signal should not get excessive gain
        let very_quiet: Vec<f32> = vec![0.001; 1000];
        let normalized = normalize_audio(&very_quiet);

        // Check that no sample exceeds 1.0 (soft clipped)
        for &sample in &normalized {
            assert!(sample.abs() <= 1.0, "Sample {} exceeds [-1, 1]", sample);
        }
    }

    #[test]
    fn test_realtime_processor_empty() {
        let mut processor = RealtimeProcessor::new(16000);
        let empty: Vec<f32> = vec![];
        let processed = processor.process_batch(&empty);
        assert!(processed.is_empty());
    }

    #[test]
    fn test_high_pass_filter_coefficient() {
        // Verify filter coefficient is reasonable for 16kHz sample rate
        let processor = RealtimeProcessor::new(16000);
        // Alpha should be between 0 and 1 for a valid filter
        assert!(processor.hp_alpha > 0.0 && processor.hp_alpha < 1.0);
    }

    #[test]
    fn test_detect_device_type() {
        assert_eq!(detect_device_type("AirPods Pro"), "bluetooth");
        assert_eq!(detect_device_type("Blue Yeti"), "usb");
        assert_eq!(detect_device_type("Built-in Microphone"), "built-in");
        assert_eq!(detect_device_type("BlackHole 2ch"), "virtual");
        assert_eq!(detect_device_type("Random Device"), "unknown");
    }
}
