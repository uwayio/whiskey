pub mod acceleration;
mod audio;
mod hotkey;
mod indicator_window;
pub mod keychain;
mod media_control;
pub mod model_manager;
mod output;
mod settings;
mod transcription;
mod ai_enhance;
mod validation;
pub mod vad;
mod text_cleanup;
pub mod calibration;
pub mod providers;
pub mod vocabulary;

#[cfg(test)]
pub mod recording_test;

use log::{debug, error, warn};
use std::sync::{Arc, Mutex as StdMutex};
use tauri::{Manager, Emitter};
use tokio::sync::Mutex;

pub use settings::Settings;

pub struct AppState {
    pub settings: Arc<Mutex<Settings>>,
    pub is_recording: Arc<StdMutex<bool>>,
    pub is_stopping: Arc<StdMutex<bool>>, // Prevents concurrent stop operations
    pub audio_recorder: Arc<StdMutex<Option<audio::AudioRecorder>>>,
    pub whisper_context: Arc<Mutex<Option<transcription::WhisperContext>>>,
    /// Selected text captured when recording starts (for prompt mode)
    pub selected_text: Arc<StdMutex<Option<String>>>,
    pub calibration_progress: Arc<StdMutex<Option<calibration::CalibrationProgress>>>,
    /// Tracks which media players were paused when recording started
    pub paused_media: Arc<StdMutex<Option<media_control::PausedMedia>>>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            settings: Arc::new(Mutex::new(Settings::default())),
            is_recording: Arc::new(StdMutex::new(false)),
            is_stopping: Arc::new(StdMutex::new(false)),
            audio_recorder: Arc::new(StdMutex::new(None)),
            whisper_context: Arc::new(Mutex::new(None)),
            selected_text: Arc::new(StdMutex::new(None)),
            calibration_progress: Arc::new(StdMutex::new(None)),
            paused_media: Arc::new(StdMutex::new(None)),
        }
    }
}

/// Helper function to resume any paused media players and clear the paused state.
/// Used in error paths and when recording stops to ensure media is always resumed.
fn resume_and_clear_paused_media(state: &AppState) {
    if let Ok(mut paused_media) = state.paused_media.lock() {
        if let Some(ref paused) = *paused_media {
            debug!("[recording] resuming paused media players");
            media_control::resume_media_players(paused);
        }
        *paused_media = None;
    }
}

#[tauri::command]
async fn is_configured(state: tauri::State<'_, AppState>) -> Result<bool, String> {
    let settings = state.settings.lock().await;
    let whisper_ctx = state.whisper_context.lock().await;
    Ok(whisper_ctx.is_some() || settings.whisper_model_path().is_some())
}

#[tauri::command]
async fn get_settings(state: tauri::State<'_, AppState>) -> Result<Settings, String> {
    let settings = state.settings.lock().await;
    Ok(settings.clone())
}

#[tauri::command]
async fn save_settings(
    state: tauri::State<'_, AppState>,
    settings: Settings,
) -> Result<(), String> {
    let mut current = state.settings.lock().await;
    *current = settings.clone();
    current.save().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn validate_api_key(provider: String, key: String) -> Result<bool, String> {
    use validator::Validate;

    // Validate inputs before processing
    let request = validation::ValidateApiKeyRequest::new(provider.clone(), key.clone());
    if let Err(errors) = request.validate() {
        return Err(validation::validation_error_to_string(errors));
    }

    match provider.as_str() {
        "openai" => providers::openai::validate_key(&key).await,
        "anthropic" => providers::claude::validate_key(&key).await,
        _ => Err("Unknown provider".to_string()),
    }
}

#[tauri::command]
async fn download_whisper_model(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
    model: String,
) -> Result<(), String> {
    use validator::Validate;

    // Validate model name
    let request = validation::DownloadModelRequest::new(model.clone());
    if let Err(errors) = request.validate() {
        return Err(validation::validation_error_to_string(errors));
    }

    let app_clone = app.clone();
    let model_path = transcription::download_model(&app, &model, move |progress| {
        let _ = app_clone.emit("download-progress", progress);
    })
    .await
    .map_err(|e| e.to_string())?;

    // Initialize whisper context with the downloaded model
    let ctx = transcription::WhisperContext::new(&model_path)
        .map_err(|e| e.to_string())?;

    let mut whisper_ctx = state.whisper_context.lock().await;
    *whisper_ctx = Some(ctx);

    // Update settings with model path
    let mut settings = state.settings.lock().await;
    settings.set_whisper_model_path(model_path);
    settings.save().map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
async fn start_recording(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
) -> Result<(), String> {
    debug!("[recording] start_recording: command invoked");

    // Set is_recording = true FIRST to prevent race condition with stop_recording
    {
        let mut is_recording = state.is_recording.lock().map_err(|e| e.to_string())?;
        if *is_recording {
            debug!("[recording] start_recording: already recording, skipping");
            return Ok(());
        }
        *is_recording = true;
    }

    // Check for selected text BEFORE recording starts (for prompt mode)
    // Note: get_selected_text() has a ~100ms delay
    let selected = match output::get_selected_text() {
        Ok(text) => {
            if let Some(ref t) = text {
                debug!("[recording] start_recording: captured selected text ({} chars)", t.len());
            } else {
                debug!("[recording] start_recording: no text selected");
            }
            text
        }
        Err(e) => {
            debug!("[recording] start_recording: failed to get selected text: {}", e);
            None
        }
    };

    // Store selected text in state
    {
        let mut selected_text = state.selected_text.lock().map_err(|e| e.to_string())?;
        *selected_text = selected.clone();
    }

    // Pause media players if setting is enabled
    {
        let settings = state.settings.lock().await;
        if settings.pause_media_during_recording {
            debug!("[recording] start_recording: pausing media players");
            let paused = media_control::pause_media_players();
            if let Ok(mut paused_media) = state.paused_media.lock() {
                *paused_media = Some(paused);
            }
        }
    }

    // Get selected input device from settings
    let selected_device = {
        let settings = state.settings.lock().await;
        settings.selected_input_device.clone()
    };

    // Check microphone status before creating recorder
    let mic_status = audio::check_microphone_status(selected_device.as_deref());
    if let Some(warning) = &mic_status.warning {
        warn!("[recording] start_recording: microphone warning: {}", warning);
        // If no devices at all, we can't record
        if !mic_status.has_input_devices {
            if let Ok(mut is_recording) = state.is_recording.lock() {
                *is_recording = false;
            }
            resume_and_clear_paused_media(&state);
            return Err(warning.clone());
        }
    }

    debug!("[recording] start_recording: creating AudioRecorder with device: {:?}", selected_device);
    let mut recorder = match audio::AudioRecorder::with_device(selected_device) {
        Ok(r) => r,
        Err(e) => {
            debug!("[recording] start_recording: AudioRecorder::with_device() failed: {}", e);
            // Reset is_recording flag on error
            if let Ok(mut is_recording) = state.is_recording.lock() {
                *is_recording = false;
            }
            // Resume any media that was paused before the error
            resume_and_clear_paused_media(&state);
            return Err(e.to_string());
        }
    };

    debug!("[recording] start_recording: calling recorder.start()");
    if let Err(e) = recorder.start() {
        debug!("[recording] start_recording: recorder.start() failed: {}", e);
        // Reset is_recording flag on error
        if let Ok(mut is_recording) = state.is_recording.lock() {
            *is_recording = false;
        }
        // Resume any media that was paused before the error
        resume_and_clear_paused_media(&state);
        return Err(e.to_string());
    }

    {
        let mut audio_recorder = state.audio_recorder.lock().map_err(|e| e.to_string())?;
        *audio_recorder = Some(recorder);
    }

    debug!("[recording] start_recording: recording started successfully");
    // Emit recording state with mode info
    let mode = if selected.is_some() { "prompt" } else { "transcribe" };
    let _ = app.emit("recording-state", serde_json::json!({ "recording": true, "mode": mode }));

    // Show floating indicator
    let indicator_message = if selected.is_some() {
        "Listening for instruction..."
    } else {
        "Listening"
    };
    if let Err(e) = indicator_window::show_indicator(&app, "listening", Some(indicator_message)) {
        debug!("[recording] start_recording: failed to show indicator: {}", e);
    }

    Ok(())
}

/// Stop recording and return raw audio data (for calibration)
/// Unlike stop_recording, this returns the audio instead of transcribing it
#[tauri::command]
async fn stop_recording_for_calibration(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
) -> Result<Vec<f32>, String> {
    debug!("[recording] stop_recording_for_calibration: command invoked");

    // Prevent concurrent stop operations
    {
        let mut is_stopping = state.is_stopping.lock().map_err(|e| e.to_string())?;
        if *is_stopping {
            debug!("[recording] stop_recording_for_calibration: already stopping, skipping");
            return Ok(Vec::new());
        }
        *is_stopping = true;
    }

    let is_stopping_flag = state.is_stopping.clone();

    // Wait for recorder to be available
    let mut attempts = 0;
    let max_attempts = 30;

    let audio_data = loop {
        {
            let is_recording = state.is_recording.lock().map_err(|e| e.to_string())?;
            if !*is_recording {
                debug!("[recording] stop_recording_for_calibration: not recording, skipping");
                if let Ok(mut is_stopping) = is_stopping_flag.lock() {
                    *is_stopping = false;
                }
                return Ok(Vec::new());
            }
        }

        {
            let mut audio_recorder = state.audio_recorder.lock().map_err(|e| e.to_string())?;
            if let Some(recorder) = audio_recorder.take() {
                let mut is_recording = state.is_recording.lock().map_err(|e| e.to_string())?;
                *is_recording = false;

                // Clear selected text
                let mut selected = state.selected_text.lock().map_err(|e| e.to_string())?;
                selected.take();

                debug!("[recording] stop_recording_for_calibration: stopping recorder");
                let audio = recorder.stop().map_err(|e| {
                    debug!("[recording] stop_recording_for_calibration: recorder.stop() failed: {}", e);
                    e.to_string()
                })?;

                break audio;
            }
        }

        attempts += 1;
        if attempts >= max_attempts {
            debug!("[recording] stop_recording_for_calibration: timeout waiting for recorder");
            if let Ok(mut is_recording) = state.is_recording.lock() {
                *is_recording = false;
            }
            if let Ok(mut is_stopping) = is_stopping_flag.lock() {
                *is_stopping = false;
            }
            // Resume any media that was paused before timeout
            resume_and_clear_paused_media(&state);
            return Err("Recording setup timed out".to_string());
        }

        debug!("[recording] stop_recording_for_calibration: waiting for recorder (attempt {})", attempts);
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    };

    // Resume media players that were paused when recording started
    resume_and_clear_paused_media(&state);

    // Apply VAD to filter out non-speech
    let filtered_audio = vad::filter_with_fallback(&audio_data);

    // Pad if too short
    const MIN_SAMPLES: usize = 16000;
    let final_audio = if filtered_audio.len() < MIN_SAMPLES {
        let mut padded = filtered_audio;
        padded.resize(MIN_SAMPLES, 0.0);
        padded
    } else {
        filtered_audio
    };

    debug!("[recording] stop_recording_for_calibration: returning {} audio samples", final_audio.len());
    let _ = app.emit("recording-state", serde_json::json!({ "recording": false, "mode": "transcribe" }));

    // Reset is_stopping flag
    if let Ok(mut is_stopping) = is_stopping_flag.lock() {
        *is_stopping = false;
    }

    Ok(final_audio)
}

#[tauri::command]
async fn stop_recording(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
) -> Result<(), String> {
    debug!("[recording] stop_recording: command invoked");

    // Prevent concurrent stop operations
    {
        let mut is_stopping = state.is_stopping.lock().map_err(|e| e.to_string())?;
        if *is_stopping {
            debug!("[recording] stop_recording: already stopping, skipping");
            return Ok(());
        }
        *is_stopping = true;
    }

    // Clone state for cleanup - we'll reset is_stopping at the end
    let is_stopping_flag = state.is_stopping.clone();

    // Wait for recorder to be available (handles race condition with start_recording)
    let mut attempts = 0;
    let max_attempts = 30; // 30 * 50ms = 1.5 seconds max wait

    let (audio_data, selected_text) = loop {
        {
            let is_recording = state.is_recording.lock().map_err(|e| e.to_string())?;
            if !*is_recording {
                debug!("[recording] stop_recording: not recording, skipping");
                // Reset is_stopping flag before returning
                if let Ok(mut is_stopping) = is_stopping_flag.lock() {
                    *is_stopping = false;
                }
                return Ok(());
            }
        }

        {
            let mut audio_recorder = state.audio_recorder.lock().map_err(|e| e.to_string())?;
            if let Some(recorder) = audio_recorder.take() {
                // Got the recorder, proceed with stopping
                let mut is_recording = state.is_recording.lock().map_err(|e| e.to_string())?;
                *is_recording = false;

                // Get and clear selected text
                let mut selected = state.selected_text.lock().map_err(|e| e.to_string())?;
                let selected_text = selected.take();

                debug!("[recording] stop_recording: stopping recorder");
                let audio = recorder.stop().map_err(|e| {
                    debug!("[recording] stop_recording: recorder.stop() failed: {}", e);
                    e.to_string()
                })?;

                break (audio, selected_text);
            }
        }

        // Recorder not ready yet, wait a bit
        attempts += 1;
        if attempts >= max_attempts {
            debug!("[recording] stop_recording: timeout waiting for recorder");
            // Reset flags before returning error
            if let Ok(mut is_recording) = state.is_recording.lock() {
                *is_recording = false;
            }
            if let Ok(mut is_stopping) = is_stopping_flag.lock() {
                *is_stopping = false;
            }
            // Resume any media that was paused before timeout
            resume_and_clear_paused_media(&state);
            return Err("Recording setup timed out".to_string());
        }

        debug!("[recording] stop_recording: waiting for recorder (attempt {})", attempts);
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    };

    // Resume media players that were paused when recording started
    resume_and_clear_paused_media(&state);

    // Apply VAD to filter out non-speech (reduces hallucinations, preserves word edges)
    let filtered_audio = vad::filter_with_fallback(&audio_data);

    // Check minimum audio duration (Whisper needs at least 1 second = 16000 samples at 16kHz)
    const MIN_SAMPLES: usize = 16000; // 1 second at 16kHz
    let final_audio = if filtered_audio.len() < MIN_SAMPLES {
        debug!("[recording] stop_recording: audio too short after VAD ({} samples, need {}), padding with silence",
                 filtered_audio.len(), MIN_SAMPLES);
        // Pad with silence to meet minimum requirement
        let mut padded = filtered_audio;
        padded.resize(MIN_SAMPLES, 0.0);
        padded
    } else {
        filtered_audio
    };

    debug!("[recording] stop_recording: got {} audio samples", final_audio.len());
    if let Some(ref text) = selected_text {
        debug!("[recording] stop_recording: prompt mode with {} chars of selected text", text.len());
    }
    let _ = app.emit("recording-state", serde_json::json!({ "recording": false, "mode": "transcribe" }));

    // Update indicator to "thinking" state
    if let Err(e) = indicator_window::set_indicator_state(&app, "thinking", Some("Thinking")) {
        debug!("[recording] stop_recording: failed to update indicator: {}", e);
    }

    // Process transcription in background
    let app_clone = app.clone();
    let settings = state.settings.lock().await.clone();
    let whisper_ctx = state.whisper_context.clone();

    debug!("[recording] stop_recording: spawning transcription task");
    tokio::spawn(async move {
        match process_transcription(whisper_ctx, settings, final_audio, selected_text).await {
            Ok(result) => {
                let _ = app_clone.emit("transcription-complete", &result);
                // Show "done" indicator and auto-hide after 1.5 seconds
                indicator_window::show_done_and_hide(app_clone, Some("Done".to_string()), 1500);
            }
            Err(e) => {
                debug!("[recording] stop_recording: transcription failed: {}", e);
                let _ = app_clone.emit("transcription-error", e.clone());
                // Show "error" indicator and auto-hide after 3 seconds
                indicator_window::show_error_and_hide(app_clone, Some(e), 3000);
            }
        }
    });

    // Reset is_stopping flag
    if let Ok(mut is_stopping) = is_stopping_flag.lock() {
        *is_stopping = false;
    }

    Ok(())
}

/// Test command that simulates recording with synthetic audio.
/// Generates a 2-second silent audio clip and runs it through transcription.
#[tauri::command]
async fn test_transcription(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
) -> Result<(), String> {
    debug!("[recording] test_transcription: generating synthetic audio...");

    // Generate 2 seconds of near-silent audio at 16kHz (whisper's expected rate)
    // Adding tiny amount of noise to avoid potential issues with pure silence
    let sample_rate = 16000;
    let duration_secs = 2;
    let num_samples = sample_rate * duration_secs;

    let audio_data: Vec<f32> = (0..num_samples)
        .map(|i| {
            // Very quiet noise + faint tone to give whisper something to process
            let t = i as f32 / sample_rate as f32;
            let noise = (((i as u64).wrapping_mul(1234567)) % 1000) as f32 / 100000.0 - 0.005;
            let tone = (2.0 * std::f32::consts::PI * 440.0 * t).sin() * 0.001;
            noise + tone
        })
        .collect();

    debug!("[recording] test_transcription: generated {} samples ({} seconds)",
             audio_data.len(), duration_secs);

    let app_clone = app.clone();
    let settings = state.settings.lock().await.clone();
    let whisper_ctx = state.whisper_context.clone();

    // Emit recording state to show UI feedback
    let _ = app.emit("recording-state", serde_json::json!({ "recording": true, "mode": "transcribe" }));
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    let _ = app.emit("recording-state", serde_json::json!({ "recording": false, "mode": "transcribe" }));

    debug!("[recording] test_transcription: starting transcription...");

    tokio::spawn(async move {
        match process_transcription(whisper_ctx, settings, audio_data, None).await {
            Ok(result) => {
                debug!("[recording] test_transcription: succeeded, text: '{}'", result.text);
                let _ = app_clone.emit("transcription-complete", result);
            }
            Err(e) => {
                debug!("[recording] test_transcription: failed: {}", e);
                let _ = app_clone.emit("transcription-error", e);
            }
        }
    });

    Ok(())
}

async fn process_transcription(
    whisper_ctx: Arc<Mutex<Option<transcription::WhisperContext>>>,
    settings: Settings,
    audio_data: Vec<f32>,
    selected_text: Option<String>,
) -> Result<TranscriptionResult, String> {
    debug!("[recording] process_transcription: starting with {} samples", audio_data.len());

    // Build initial prompt from custom vocabulary (primes Whisper for domain-specific terms)
    let initial_prompt = settings.build_initial_prompt();
    if let Some(ref prompt) = initial_prompt {
        debug!("[recording] process_transcription: using initial prompt: '{}'", prompt);
    }

    // Transcribe or translate audio (voice input)
    let raw_voice_input = {
        let ctx = whisper_ctx.lock().await;
        if let Some(ref ctx) = *ctx {
            if settings.translate_to_english {
                // Translation mode: auto-detect source language, output English
                debug!("[recording] process_transcription: TRANSLATION MODE - translating to English, beam_size {}...", settings.beam_size);
                ctx.translate_to_english_full(
                    &audio_data,
                    settings.beam_size,
                    initial_prompt.as_deref(),
                    settings.segment_filter_threshold,
                ).map_err(|e| {
                    debug!("[recording] process_transcription: translate_to_english() failed: {}", e);
                    e.to_string()
                })?
            } else {
                // Standard transcription mode with optional vocabulary priming
                debug!("[recording] process_transcription: transcribing with language '{}', beam_size {}...", settings.language, settings.beam_size);
                ctx.transcribe_full(
                    &audio_data,
                    &settings.language,
                    settings.beam_size,
                    initial_prompt.as_deref(),
                    settings.segment_filter_threshold,
                ).map_err(|e| {
                    debug!("[recording] process_transcription: transcribe() failed: {}", e);
                    e.to_string()
                })?
            }
        } else {
            debug!("[recording] process_transcription: whisper context is None!");
            return Err("Whisper not initialized".to_string());
        }
    };

    // Apply post-processing (vocabulary replacements, filler word removal, repetition cleanup)
    // Get vocabulary entries from enabled categories
    let vocab_entries: Vec<_> = settings.vocabulary_settings.entries
        .iter()
        .filter(|e| settings.vocabulary_settings.enabled_categories.contains(&e.category))
        .cloned()
        .collect();

    let voice_input = text_cleanup::post_process_with_vocabulary(
        &raw_voice_input,
        settings.remove_filler_words,
        settings.remove_repetitions,
        settings.remove_filler_words, // self-corrections tied to filler removal
        &vocab_entries,
    );

    if settings.remove_filler_words || settings.remove_repetitions || !vocab_entries.is_empty() {
        debug!("[recording] process_transcription: raw input: '{}'", raw_voice_input);
        debug!("[recording] process_transcription: after cleanup: '{}' (vocab entries: {})", voice_input, vocab_entries.len());
    } else {
        debug!("[recording] process_transcription: voice input: '{}'", voice_input);
    }

    // Determine mode: prompt (with selected text) or regular transcription
    let (text, enhanced_text, mode) = if let Some(ref selected) = selected_text {
        // PROMPT MODE: Use voice input as instruction to transform selected text
        debug!("[recording] process_transcription: PROMPT MODE - transforming selected text");

        let transformed = match settings.ai_provider.as_str() {
            "openai" if !settings.openai_api_key.is_empty() => {
                debug!("[recording] process_transcription: using OpenAI for transformation");
                match ai_enhance::transform_with_openai(&settings.openai_api_key, selected, &voice_input).await {
                    Ok(result) => {
                        debug!("[recording] process_transcription: transformation succeeded");
                        Some(result)
                    }
                    Err(e) => {
                        warn!("Text transformation failed: {}", e);
                        None
                    }
                }
            }
            "anthropic" if !settings.anthropic_api_key.is_empty() => {
                debug!("[recording] process_transcription: using Claude for transformation");
                match ai_enhance::transform_with_claude(&settings.anthropic_api_key, selected, &voice_input).await {
                    Ok(result) => {
                        debug!("[recording] process_transcription: transformation succeeded");
                        Some(result)
                    }
                    Err(e) => {
                        warn!("Text transformation failed: {}", e);
                        None
                    }
                }
            }
            _ => {
                // No AI configured - just return the voice input as-is
                debug!("[recording] process_transcription: no AI configured, returning voice input");
                None
            }
        };

        // In prompt mode, the "text" is the instruction, "enhanced_text" is the transformed result
        (voice_input.clone(), transformed, "prompt")
    } else {
        // TRANSCRIPTION MODE: Regular speech-to-text with optional enhancement
        debug!("[recording] process_transcription: TRANSCRIPTION MODE");

        let enhanced = match settings.ai_provider.as_str() {
            "openai" if !settings.openai_api_key.is_empty() => {
                match ai_enhance::enhance_with_openai(&settings.openai_api_key, &voice_input).await {
                    Ok(enhanced) => Some(enhanced),
                    Err(e) => {
                        warn!("AI enhancement failed: {}", e);
                        None
                    }
                }
            }
            "anthropic" if !settings.anthropic_api_key.is_empty() => {
                match ai_enhance::enhance_with_claude(&settings.anthropic_api_key, &voice_input).await {
                    Ok(enhanced) => Some(enhanced),
                    Err(e) => {
                        warn!("AI enhancement failed: {}", e);
                        None
                    }
                }
            }
            _ => None,
        };

        (voice_input, enhanced, "transcribe")
    };

    let final_text = enhanced_text.as_ref().unwrap_or(&text);
    debug!("[recording] process_transcription: final output ({} mode): '{}'", mode, final_text);

    // Copy to clipboard and optionally paste
    if let Err(e) = output::copy_to_clipboard(final_text) {
        warn!("Clipboard error: {}", e);
    }

    if settings.auto_paste {
        // Small delay to ensure clipboard is ready
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        if let Err(e) = output::simulate_paste() {
            warn!("Paste simulation error: {}", e);
        }
    }

    Ok(TranscriptionResult {
        text,
        enhanced_text,
        mode: mode.to_string(),
        timestamp: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64,
    })
}

#[derive(Clone, serde::Serialize)]
pub struct TranscriptionResult {
    text: String,
    enhanced_text: Option<String>,
    mode: String, // "transcribe" or "prompt"
    timestamp: u64,
}

// Indicator window commands
#[tauri::command]
fn show_status_indicator(app: tauri::AppHandle, state: String, message: Option<String>) -> Result<(), String> {
    use validator::Validate;

    let request = validation::IndicatorStateRequest::new(state.clone(), message.clone());
    if let Err(errors) = request.validate() {
        return Err(validation::validation_error_to_string(errors));
    }

    indicator_window::show_indicator(&app, &state, message.as_deref())
}

#[tauri::command]
fn hide_status_indicator(app: tauri::AppHandle) -> Result<(), String> {
    indicator_window::hide_indicator(&app)
}

#[tauri::command]
fn set_status_indicator_state(app: tauri::AppHandle, state: String, message: Option<String>) -> Result<(), String> {
    use validator::Validate;

    let request = validation::IndicatorStateRequest::new(state.clone(), message.clone());
    if let Err(errors) = request.validate() {
        return Err(validation::validation_error_to_string(errors));
    }

    indicator_window::set_indicator_state(&app, &state, message.as_deref())
}

// Hotkey management commands
#[tauri::command]
fn update_hotkey(app: tauri::AppHandle, new_hotkey: String) -> Result<(), String> {
    use validator::Validate;

    let request = validation::UpdateHotkeyRequest::new(new_hotkey.clone());
    if let Err(errors) = request.validate() {
        return Err(validation::validation_error_to_string(errors));
    }

    hotkey::update_global_shortcut(&app, &new_hotkey).map_err(|e| e.to_string())
}

// Acceleration detection commands
#[tauri::command]
fn detect_acceleration() -> acceleration::AccelerationInfo {
    acceleration::detect_acceleration()
}

#[tauri::command]
fn get_recommended_model() -> String {
    let info = acceleration::detect_acceleration();
    info.recommended_model
}

#[tauri::command]
fn get_downloaded_models(app: tauri::AppHandle) -> Result<Vec<model_manager::ModelInfo>, String> {
    let models_dir = model_manager::get_models_dir(&app).map_err(|e| e.to_string())?;
    Ok(model_manager::list_models(&models_dir))
}

#[tauri::command]
async fn download_model_with_acceleration(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
    model: String,
    include_coreml: bool,
) -> Result<(), String> {
    use validator::Validate;

    // Validate model name
    let request = validation::DownloadModelRequest::new(model.clone());
    if let Err(errors) = request.validate() {
        return Err(validation::validation_error_to_string(errors));
    }

    let models_dir = model_manager::get_models_dir(&app).map_err(|e| e.to_string())?;

    let app_clone = app.clone();
    let progress_callback = move |progress: model_manager::DownloadProgress| {
        let _ = app_clone.emit("model-download-progress", &progress);
    };

    let (ggml_path, coreml_path) = if include_coreml {
        model_manager::download_model_with_coreml(&models_dir, &model, progress_callback)
            .await
            .map_err(|e| e.to_string())?
    } else {
        let path = model_manager::download_ggml_model(&models_dir, &model, progress_callback)
            .await
            .map_err(|e| e.to_string())?;
        (path, None)
    };

    // Determine the backend to use
    let accel_info = acceleration::detect_acceleration();
    let preferred_backend = if include_coreml && coreml_path.is_some() && accel_info.coreml_available {
        acceleration::Backend::CoreML
    } else if accel_info.metal_available {
        acceleration::Backend::Metal
    } else {
        accel_info.recommended_backend
    };

    // Initialize whisper context with the downloaded model
    let coreml_path_str = coreml_path.as_ref().map(|p| p.to_string_lossy().to_string());
    let ctx = transcription::WhisperContext::new_with_backend(
        &ggml_path.to_string_lossy(),
        coreml_path_str.as_deref(),
        preferred_backend,
    ).map_err(|e| e.to_string())?;

    let mut whisper_ctx = state.whisper_context.lock().await;
    *whisper_ctx = Some(ctx);

    // Update settings with model paths
    let mut settings = state.settings.lock().await;
    settings.set_whisper_model_path(ggml_path.to_string_lossy().to_string());
    if let Some(coreml) = coreml_path {
        settings.set_coreml_model_path(coreml.to_string_lossy().to_string());
        settings.coreml_enabled = true;
    }
    settings.save().map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
fn delete_model_files(app: tauri::AppHandle, model: String) -> Result<(), String> {
    let models_dir = model_manager::get_models_dir(&app).map_err(|e| e.to_string())?;
    model_manager::delete_model(&models_dir, &model).map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_transcription_info(
    state: tauri::State<'_, AppState>,
) -> Result<transcription::TranscriptionInfo, String> {
    let whisper_ctx = state.whisper_context.lock().await;
    let settings = state.settings.lock().await;

    if let Some(ref ctx) = *whisper_ctx {
        Ok(transcription::TranscriptionInfo {
            backend: format!("{:?}", ctx.backend()),
            model: settings.whisper_model.clone(),
            coreml_enabled: settings.coreml_enabled,
        })
    } else {
        Err("Whisper not initialized".to_string())
    }
}

#[tauri::command]
fn get_audio_device_info() -> Result<audio::AudioDeviceInfo, String> {
    audio::get_audio_device_info().map_err(|e| e.to_string())
}

#[tauri::command]
async fn list_input_devices(
    state: tauri::State<'_, AppState>,
) -> Result<Vec<audio::AudioInputDevice>, String> {
    let settings = state.settings.lock().await;
    audio::list_input_devices(settings.selected_input_device.as_deref())
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn select_input_device(
    state: tauri::State<'_, AppState>,
    device_id: Option<String>,
) -> Result<(), String> {
    let mut settings = state.settings.lock().await;
    settings.selected_input_device = device_id;
    settings.save().map_err(|e| e.to_string())?;
    debug!("[audio] Selected input device: {:?}", settings.selected_input_device);
    Ok(())
}

#[tauri::command]
async fn check_microphone_status(
    state: tauri::State<'_, AppState>,
) -> Result<audio::MicrophoneStatus, String> {
    let settings = state.settings.lock().await;
    Ok(audio::check_microphone_status(settings.selected_input_device.as_deref()))
}

#[tauri::command]
fn check_accessibility_permission() -> bool {
    hotkey::check_accessibility_permission()
}

#[tauri::command]
fn request_accessibility_permission() -> Result<(), String> {
    hotkey::request_accessibility_permission().map_err(|e| e.to_string())
}

#[tauri::command]
fn get_calibration_sentences() -> Vec<&'static str> {
    calibration::CALIBRATION_SENTENCES.to_vec()
}

#[tauri::command]
async fn get_calibration_status(
    state: tauri::State<'_, AppState>,
) -> Result<Option<calibration::CalibrationProgress>, String> {
    let progress = state.calibration_progress.lock().map_err(|e| e.to_string())?;
    Ok(progress.clone())
}

#[tauri::command]
async fn get_calibration_result(
    state: tauri::State<'_, AppState>,
) -> Result<Option<calibration::CalibrationResult>, String> {
    let settings = state.settings.lock().await;
    Ok(settings.calibration_result.clone())
}

#[tauri::command]
async fn start_calibration(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
    samples: Vec<calibration::CalibrationSample>,
) -> Result<(), String> {
    let settings = state.settings.clone();
    let progress_state = state.calibration_progress.clone();
    let whisper_ctx = state.whisper_context.clone();

    tauri::async_runtime::spawn(async move {
        if let Err(e) = calibration::run_calibration(
            app,
            settings,
            progress_state,
            whisper_ctx,
            samples,
        ).await {
            error!("Calibration failed: {}", e);
        }
    });

    Ok(())
}

// --- Vocabulary management commands ---

#[tauri::command]
async fn get_vocabulary_settings(
    state: tauri::State<'_, AppState>,
) -> Result<vocabulary::VocabularySettings, String> {
    let settings = state.settings.lock().await;
    Ok(settings.vocabulary_settings.clone())
}

#[tauri::command]
async fn save_vocabulary_settings(
    state: tauri::State<'_, AppState>,
    vocabulary_settings: vocabulary::VocabularySettings,
) -> Result<(), String> {
    let mut settings = state.settings.lock().await;
    settings.vocabulary_settings = vocabulary_settings;
    settings.save().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn add_vocabulary_entry(
    state: tauri::State<'_, AppState>,
    entry: vocabulary::VocabularyEntry,
) -> Result<(), String> {
    let mut settings = state.settings.lock().await;
    settings.vocabulary_settings.entries.push(entry);
    settings.save().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn remove_vocabulary_entry(
    state: tauri::State<'_, AppState>,
    term: String,
) -> Result<(), String> {
    let mut settings = state.settings.lock().await;
    settings.vocabulary_settings.entries.retain(|e| e.term != term);
    settings.save().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn toggle_vocabulary_category(
    state: tauri::State<'_, AppState>,
    category: String,
    enabled: bool,
) -> Result<(), String> {
    let mut settings = state.settings.lock().await;
    if enabled {
        if !settings.vocabulary_settings.enabled_categories.contains(&category) {
            settings.vocabulary_settings.enabled_categories.push(category);
        }
    } else {
        settings.vocabulary_settings.enabled_categories.retain(|c| c != &category);
    }
    settings.save().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn get_vocabulary_categories() -> Vec<&'static str> {
    vocabulary::CATEGORIES.to_vec()
}

#[tauri::command]
fn get_preset_vocabulary(category: String) -> Vec<vocabulary::VocabularyEntry> {
    vocabulary::get_preset_terms(&category)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Initialize logger - only in debug builds to avoid leaking info in production
    #[cfg(debug_assertions)]
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("whiskey=debug"))
        .init();

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_store::Builder::default().build())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .manage(AppState::default())
        .setup(|app| {
            // Load settings
            let state: tauri::State<AppState> = app.state();
            let settings_clone = state.settings.clone();
            let whisper_ctx_clone = state.whisper_context.clone();

            tauri::async_runtime::spawn(async move {
                debug!("[recording] startup: loading settings...");
                let mut settings = settings_clone.lock().await;
                if let Err(e) = settings.load() {
                    debug!("[recording] startup: failed to load settings: {}", e);
                } else {
                    debug!("[recording] startup: settings loaded successfully");
                }

                // Try to initialize whisper if model exists
                debug!("[recording] startup: whisper_model_path = {:?}", settings.whisper_model_path());
                if let Some(model_path) = settings.whisper_model_path() {
                    let path_exists = std::path::Path::new(&model_path).exists();
                    debug!("[recording] startup: model path '{}' exists: {}", model_path, path_exists);
                    if path_exists {
                        debug!("[recording] startup: initializing whisper context...");

                        // Detect acceleration and determine backend
                        let accel_info = acceleration::detect_acceleration();
                        let coreml_path = settings.coreml_model_path();
                        let coreml_exists = coreml_path.as_ref()
                            .map(|p| std::path::Path::new(p).exists())
                            .unwrap_or(false);

                        let preferred_backend = if settings.coreml_enabled && coreml_exists && accel_info.coreml_available {
                            acceleration::Backend::CoreML
                        } else {
                            accel_info.recommended_backend
                        };

                        debug!("[recording] startup: coreml_enabled = {}, coreml_exists = {}", settings.coreml_enabled, coreml_exists);
                        debug!("[recording] startup: preferred_backend = {:?}", preferred_backend);

                        match transcription::WhisperContext::new_with_backend(
                            &model_path,
                            coreml_path.as_deref(),
                            preferred_backend,
                        ) {
                            Ok(ctx) => {
                                let mut whisper = whisper_ctx_clone.lock().await;
                                *whisper = Some(ctx);
                                debug!("[recording] startup: whisper context initialized successfully");
                            }
                            Err(e) => debug!("[recording] startup: failed to load Whisper model: {}", e),
                        }
                    }
                } else {
                    debug!("[recording] startup: no whisper_model_path configured, whisper context will be None");
                }
            });

            // Pre-create the indicator window on the main thread
            // This is required because WebviewWindow creation must happen on the main thread on macOS
            if let Err(e) = indicator_window::create_indicator_window(app.handle()) {
                error!("Failed to create indicator window: {}", e);
            } else {
                debug!("Indicator window created successfully");
            }

            // Setup global shortcut
            let app_handle = app.handle().clone();
            hotkey::setup_global_shortcut(app_handle)?;

            // Open DevTools in debug mode
            #[cfg(debug_assertions)]
            if let Some(window) = app.get_webview_window("main") {
                window.open_devtools();
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            is_configured,
            get_settings,
            save_settings,
            validate_api_key,
            download_whisper_model,
            start_recording,
            stop_recording,
            stop_recording_for_calibration,
            test_transcription,
            show_status_indicator,
            hide_status_indicator,
            set_status_indicator_state,
            update_hotkey,
            check_accessibility_permission,
            request_accessibility_permission,
            detect_acceleration,
            get_recommended_model,
            get_downloaded_models,
            download_model_with_acceleration,
            delete_model_files,
            get_transcription_info,
            get_audio_device_info,
            list_input_devices,
            select_input_device,
            check_microphone_status,
            get_calibration_sentences,
            get_calibration_status,
            get_calibration_result,
            start_calibration,
            // Vocabulary commands
            get_vocabulary_settings,
            save_vocabulary_settings,
            add_vocabulary_entry,
            remove_vocabulary_entry,
            toggle_vocabulary_category,
            get_vocabulary_categories,
            get_preset_vocabulary,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
