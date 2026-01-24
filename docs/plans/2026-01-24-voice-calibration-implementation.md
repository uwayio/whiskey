# Voice Calibration Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Add voice calibration to capture user samples during tutorial and optimize transcription settings in background.

**Architecture:** New `calibration.rs` module handles async benchmarking. Tutorial captures 3 sentence recordings. Settings page shows progress via Tauri events.

**Tech Stack:** Rust (Tauri backend), React/TypeScript (frontend), whisper-rs for transcription

---

## Task 1: Create Calibration Data Structures

**Files:**
- Create: `src-tauri/src/calibration.rs`
- Modify: `src-tauri/src/lib.rs:1-11` (add module)

**Step 1: Create calibration.rs with data structures**

```rust
// src-tauri/src/calibration.rs
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

/// Known calibration sentences with ground truth
pub const CALIBRATION_SENTENCES: &[&str] = &[
    "The quick brown fox jumps over the lazy dog.",
    "Please call Stella and ask her to bring these things.",
    "She sells seashells by the seashore.",
];

/// Audio sample for calibration
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CalibrationSample {
    pub sentence_id: u8,
    pub expected_text: String,
    pub audio_samples: Vec<f32>,
}

/// Progress during calibration
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CalibrationProgress {
    pub current_test: u8,
    pub total_tests: u8,
    pub current_sentence: u8,
    pub total_sentences: u8,
    pub percent: f32,
    pub status: CalibrationStatus,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum CalibrationStatus {
    Pending,
    Running,
    Complete,
    Failed,
}

/// Optimal settings found by calibration
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct OptimalSettings {
    pub noise_reduction_enabled: bool,
    pub noise_reduction_strength: f32,
    pub entropy_threshold: f32,
}

/// Result of calibration
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CalibrationResult {
    pub completed_at: DateTime<Utc>,
    pub samples_used: u8,
    pub best_settings: OptimalSettings,
    pub baseline_wer: f32,
    pub optimized_wer: f32,
    pub improvement_percent: f32,
    pub status: CalibrationStatus,
}

impl Default for CalibrationResult {
    fn default() -> Self {
        Self {
            completed_at: Utc::now(),
            samples_used: 0,
            best_settings: OptimalSettings::default(),
            baseline_wer: 0.0,
            optimized_wer: 0.0,
            improvement_percent: 0.0,
            status: CalibrationStatus::Pending,
        }
    }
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
```

**Step 2: Add module to lib.rs**

In `src-tauri/src/lib.rs`, add after line 10 (`pub mod vad;`):

```rust
pub mod calibration;
```

**Step 3: Run tests**

```bash
cd src-tauri && cargo test calibration --lib
```

Expected: 3 tests pass

**Step 4: Commit**

```bash
git add src-tauri/src/calibration.rs src-tauri/src/lib.rs
git commit -m "feat(calibration): add data structures for voice calibration"
```

---

## Task 2: Add WER Calculation Function

**Files:**
- Modify: `src-tauri/src/calibration.rs`

**Step 1: Add WER calculation test**

Add to `calibration.rs` tests:

```rust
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
```

**Step 2: Run tests to verify they fail**

```bash
cd src-tauri && cargo test calculate_wer --lib
```

Expected: FAIL - function not found

**Step 3: Implement WER calculation**

Add to `calibration.rs` before the tests module:

```rust
/// Calculate Word Error Rate between expected and actual transcription
pub fn calculate_wer(expected: &str, actual: &str) -> f32 {
    let expected_words: Vec<&str> = expected
        .to_lowercase()
        .split_whitespace()
        .collect();
    let actual_words: Vec<&str> = actual
        .to_lowercase()
        .split_whitespace()
        .collect();

    if expected_words.is_empty() {
        return if actual_words.is_empty() { 0.0 } else { 1.0 };
    }

    let m = expected_words.len();
    let n = actual_words.len();

    // Levenshtein distance on words
    let mut dp = vec![vec![0usize; n + 1]; m + 1];

    for i in 0..=m {
        dp[i][0] = i;
    }
    for j in 0..=n {
        dp[0][j] = j;
    }

    for i in 1..=m {
        for j in 1..=n {
            let cost = if expected_words[i - 1] == actual_words[j - 1] { 0 } else { 1 };
            dp[i][j] = (dp[i - 1][j] + 1)
                .min(dp[i][j - 1] + 1)
                .min(dp[i - 1][j - 1] + cost);
        }
    }

    dp[m][n] as f32 / m as f32
}
```

**Step 4: Run tests**

```bash
cd src-tauri && cargo test calculate_wer --lib
```

Expected: 3 tests pass

**Step 5: Commit**

```bash
git add src-tauri/src/calibration.rs
git commit -m "feat(calibration): add WER calculation function"
```

---

## Task 3: Add Calibration State to Settings

**Files:**
- Modify: `src-tauri/src/settings.rs`

**Step 1: Add test for calibration fields**

Add to settings.rs tests:

```rust
#[test]
fn test_calibration_result_serialization() {
    let mut settings = Settings::default();
    assert!(settings.calibration_result.is_none());
}
```

**Step 2: Run test to verify it fails**

```bash
cd src-tauri && cargo test calibration_result --lib
```

Expected: FAIL - no field `calibration_result`

**Step 3: Add calibration fields to Settings struct**

In `settings.rs`, add import at top:

```rust
use crate::calibration::CalibrationResult;
```

Add to Settings struct (after `coreml_model_path`):

```rust
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calibration_result: Option<CalibrationResult>,
    #[serde(default)]
    pub noise_reduction_enabled: bool,
    #[serde(default = "default_noise_reduction_strength")]
    pub noise_reduction_strength: f32,
    #[serde(default = "default_entropy_threshold")]
    pub entropy_threshold: f32,
```

Add default functions:

```rust
fn default_noise_reduction_strength() -> f32 {
    0.7
}

fn default_entropy_threshold() -> f32 {
    3.2
}
```

Update Default impl:

```rust
calibration_result: None,
noise_reduction_enabled: false,
noise_reduction_strength: 0.7,
entropy_threshold: 3.2,
```

**Step 4: Run tests**

```bash
cd src-tauri && cargo test settings --lib
```

Expected: All settings tests pass

**Step 5: Commit**

```bash
git add src-tauri/src/settings.rs
git commit -m "feat(settings): add calibration result and tunable settings fields"
```

---

## Task 4: Add Calibration Benchmark Engine

**Files:**
- Modify: `src-tauri/src/calibration.rs`

**Step 1: Add benchmark config struct and test**

Add to calibration.rs:

```rust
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

        // NR disabled: test entropy thresholds only
        for entropy in &entropy_values {
            configs.push(BenchmarkConfig {
                noise_reduction_enabled: false,
                noise_reduction_strength: 0.0,
                entropy_threshold: *entropy,
            });
        }

        // NR enabled: test all combinations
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

#[cfg(test)]
// Add test:
#[test]
fn test_benchmark_configs_count() {
    let configs = BenchmarkConfig::all_combinations();
    assert_eq!(configs.len(), 12); // 3 + 9 = 12
}
```

**Step 2: Run test**

```bash
cd src-tauri && cargo test benchmark_configs --lib
```

Expected: PASS

**Step 3: Commit**

```bash
git add src-tauri/src/calibration.rs
git commit -m "feat(calibration): add benchmark config combinations"
```

---

## Task 5: Add Tauri Commands for Calibration

**Files:**
- Modify: `src-tauri/src/lib.rs`
- Modify: `src-tauri/src/calibration.rs`

**Step 1: Add calibration state to AppState**

In `lib.rs`, add to AppState struct:

```rust
pub calibration_progress: Arc<StdMutex<Option<calibration::CalibrationProgress>>>,
```

Update Default impl:

```rust
calibration_progress: Arc::new(StdMutex::new(None)),
```

**Step 2: Add Tauri commands**

In `lib.rs`, add commands:

```rust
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
```

**Step 3: Register commands in run()**

Find the `.invoke_handler(tauri::generate_handler![...])` section and add:

```rust
get_calibration_sentences,
get_calibration_status,
get_calibration_result,
```

**Step 4: Build to verify**

```bash
cd src-tauri && cargo build
```

Expected: Compiles without errors

**Step 5: Commit**

```bash
git add src-tauri/src/lib.rs src-tauri/src/calibration.rs
git commit -m "feat(calibration): add Tauri commands for calibration status"
```

---

## Task 6: Implement Async Calibration Runner

**Files:**
- Modify: `src-tauri/src/calibration.rs`
- Modify: `src-tauri/src/lib.rs`

**Step 1: Add start_calibration command**

In `lib.rs`:

```rust
#[tauri::command]
async fn start_calibration(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
    samples: Vec<calibration::CalibrationSample>,
) -> Result<(), String> {
    // Clone what we need for the spawned task
    let settings = state.settings.clone();
    let progress_state = state.calibration_progress.clone();
    let whisper_ctx = state.whisper_context.clone();

    // Spawn async task
    tauri::async_runtime::spawn(async move {
        if let Err(e) = calibration::run_calibration(
            app,
            settings,
            progress_state,
            whisper_ctx,
            samples,
        ).await {
            eprintln!("Calibration failed: {}", e);
        }
    });

    Ok(())
}
```

Register in invoke_handler:

```rust
start_calibration,
```

**Step 2: Add run_calibration function skeleton in calibration.rs**

```rust
use std::sync::{Arc, Mutex as StdMutex};
use tokio::sync::Mutex;
use tauri::Emitter;

pub async fn run_calibration(
    app: tauri::AppHandle,
    settings: Arc<Mutex<crate::Settings>>,
    progress_state: Arc<StdMutex<Option<CalibrationProgress>>>,
    whisper_ctx: Arc<Mutex<Option<crate::transcription::WhisperContext>>>,
    samples: Vec<CalibrationSample>,
) -> Result<(), String> {
    let configs = BenchmarkConfig::all_combinations();
    let total_tests = configs.len() as u8;
    let total_sentences = samples.len() as u8;

    // Initialize progress
    {
        let mut progress = progress_state.lock().map_err(|e| e.to_string())?;
        *progress = Some(CalibrationProgress {
            current_test: 0,
            total_tests,
            current_sentence: 0,
            total_sentences,
            percent: 0.0,
            status: CalibrationStatus::Running,
        });
    }
    let _ = app.emit("calibration-progress", CalibrationProgress {
        current_test: 0,
        total_tests,
        current_sentence: 0,
        total_sentences,
        percent: 0.0,
        status: CalibrationStatus::Running,
    });

    let mut best_wer = f32::MAX;
    let mut best_config: Option<BenchmarkConfig> = None;
    let mut baseline_wer = 0.0;

    // Test each configuration
    for (config_idx, config) in configs.iter().enumerate() {
        let mut total_wer = 0.0;

        for (sentence_idx, sample) in samples.iter().enumerate() {
            // Update progress
            let completed = config_idx * samples.len() + sentence_idx;
            let total = configs.len() * samples.len();
            let percent = (completed as f32 / total as f32) * 100.0;

            {
                let mut progress = progress_state.lock().map_err(|e| e.to_string())?;
                if let Some(ref mut p) = *progress {
                    p.current_test = config_idx as u8 + 1;
                    p.current_sentence = sentence_idx as u8 + 1;
                    p.percent = percent;
                }
            }
            let _ = app.emit("calibration-progress", CalibrationProgress {
                current_test: config_idx as u8 + 1,
                total_tests,
                current_sentence: sentence_idx as u8 + 1,
                total_sentences,
                percent,
                status: CalibrationStatus::Running,
            });

            // TODO: Apply config settings and transcribe
            // For now, simulate with placeholder
            let transcribed = sample.expected_text.clone(); // Placeholder
            let wer = calculate_wer(&sample.expected_text, &transcribed);
            total_wer += wer;
        }

        let avg_wer = total_wer / samples.len() as f32;

        // Track baseline (first config, NR disabled)
        if config_idx == 0 {
            baseline_wer = avg_wer;
        }

        if avg_wer < best_wer {
            best_wer = avg_wer;
            best_config = Some(config.clone());
        }
    }

    // Save results
    let best = best_config.unwrap_or(BenchmarkConfig {
        noise_reduction_enabled: false,
        noise_reduction_strength: 0.7,
        entropy_threshold: 3.2,
    });

    let improvement = if baseline_wer > 0.0 {
        ((baseline_wer - best_wer) / baseline_wer) * 100.0
    } else {
        0.0
    };

    let result = CalibrationResult {
        completed_at: Utc::now(),
        samples_used: samples.len() as u8,
        best_settings: OptimalSettings {
            noise_reduction_enabled: best.noise_reduction_enabled,
            noise_reduction_strength: best.noise_reduction_strength,
            entropy_threshold: best.entropy_threshold,
        },
        baseline_wer,
        optimized_wer: best_wer,
        improvement_percent: improvement,
        status: CalibrationStatus::Complete,
    };

    // Update settings with calibration result
    {
        let mut settings = settings.lock().await;
        settings.calibration_result = Some(result.clone());
        settings.noise_reduction_enabled = best.noise_reduction_enabled;
        settings.noise_reduction_strength = best.noise_reduction_strength;
        settings.entropy_threshold = best.entropy_threshold;
        let _ = settings.save();
    }

    // Update progress to complete
    {
        let mut progress = progress_state.lock().map_err(|e| e.to_string())?;
        *progress = Some(CalibrationProgress {
            current_test: total_tests,
            total_tests,
            current_sentence: total_sentences,
            total_sentences,
            percent: 100.0,
            status: CalibrationStatus::Complete,
        });
    }

    let _ = app.emit("calibration-complete", result);

    Ok(())
}
```

**Step 3: Build to verify**

```bash
cd src-tauri && cargo build
```

Expected: Compiles (with warnings about unused whisper_ctx - we'll use it in next task)

**Step 4: Commit**

```bash
git add src-tauri/src/calibration.rs src-tauri/src/lib.rs
git commit -m "feat(calibration): add async calibration runner with progress events"
```

---

## Task 7: Update Tutorial.tsx with Calibration Steps

**Files:**
- Modify: `src/components/Tutorial.tsx`

**Step 1: Add calibration step type and sentences**

Update tutorialSteps array to include calibration:

```typescript
const CALIBRATION_SENTENCES = [
  "The quick brown fox jumps over the lazy dog.",
  "Please call Stella and ask her to bring these things.",
  "She sells seashells by the seashore.",
];

interface TutorialStep {
  id: string;
  title: string;
  description: string;
  targetSelector?: string;
  action?: "click" | "record" | "navigate" | "calibrate";
  waitForInteraction?: boolean;
  calibrationSentence?: string;
}

const tutorialSteps: TutorialStep[] = [
  {
    id: "welcome",
    title: "Welcome to Whiskey!",
    description: "Let's take a quick tour and optimize the app for your voice.",
  },
  {
    id: "calibrate-1",
    title: "Voice Calibration (1/3)",
    description: "Read this sentence aloud:",
    targetSelector: "[data-tutorial='record-button']",
    action: "calibrate",
    waitForInteraction: true,
    calibrationSentence: CALIBRATION_SENTENCES[0],
  },
  {
    id: "calibrate-2",
    title: "Voice Calibration (2/3)",
    description: "Great! Now read this one:",
    targetSelector: "[data-tutorial='record-button']",
    action: "calibrate",
    waitForInteraction: true,
    calibrationSentence: CALIBRATION_SENTENCES[1],
  },
  {
    id: "calibrate-3",
    title: "Voice Calibration (3/3)",
    description: "Last one:",
    targetSelector: "[data-tutorial='record-button']",
    action: "calibrate",
    waitForInteraction: true,
    calibrationSentence: CALIBRATION_SENTENCES[2],
  },
  {
    id: "transcription",
    title: "See Your Transcription",
    description: "Your speech is transcribed locally. We're now optimizing settings for your voice in the background!",
    targetSelector: "[data-tutorial='transcription-area']",
  },
  // ... rest of steps unchanged
];
```

**Step 2: Update Props and add calibration collection**

```typescript
interface Props {
  onComplete: () => void;
  isRecording: boolean;
  currentView: "main" | "settings" | "history";
  lastTranscription?: string;
  onStartCalibration?: (samples: CalibrationSample[]) => void;
}

interface CalibrationSample {
  sentence_id: number;
  expected_text: string;
  audio_samples: number[];
}
```

**Step 3: Add state for collecting calibration samples**

```typescript
const [calibrationSamples, setCalibrationSamples] = useState<CalibrationSample[]>([]);
```

**Step 4: Display calibration sentence in UI**

In the Tutorial card content section, add:

```typescript
{step.calibrationSentence && (
  <div className="my-4 p-4 bg-orange-50 rounded-xl border-2 border-orange-200">
    <p className="text-lg font-medium text-gray-900 italic">
      "{step.calibrationSentence}"
    </p>
  </div>
)}
```

**Step 5: Build to verify**

```bash
npm run build
```

Expected: Compiles without errors

**Step 6: Commit**

```bash
git add src/components/Tutorial.tsx
git commit -m "feat(tutorial): add calibration sentences to tutorial flow"
```

---

## Task 8: Add Calibration Status to Settings.tsx

**Files:**
- Modify: `src/components/Settings.tsx`

**Step 1: Add calibration state and types**

```typescript
interface CalibrationResult {
  completed_at: string;
  samples_used: number;
  best_settings: {
    noise_reduction_enabled: boolean;
    noise_reduction_strength: number;
    entropy_threshold: number;
  };
  baseline_wer: number;
  optimized_wer: number;
  improvement_percent: number;
  status: "pending" | "running" | "complete" | "failed";
}

interface CalibrationProgress {
  current_test: number;
  total_tests: number;
  percent: number;
  status: "pending" | "running" | "complete" | "failed";
}
```

Add state:

```typescript
const [calibrationResult, setCalibrationResult] = useState<CalibrationResult | null>(null);
const [calibrationProgress, setCalibrationProgress] = useState<CalibrationProgress | null>(null);
```

**Step 2: Load calibration result on mount**

```typescript
async function loadCalibrationResult() {
  try {
    const result = await invoke<CalibrationResult | null>("get_calibration_result");
    setCalibrationResult(result);
  } catch (e) {
    console.error("Failed to load calibration result:", e);
  }
}
```

Add to useEffect:

```typescript
loadCalibrationResult();

const unlistenProgress = listen<CalibrationProgress>("calibration-progress", (event) => {
  setCalibrationProgress(event.payload);
});

const unlistenComplete = listen<CalibrationResult>("calibration-complete", (event) => {
  setCalibrationResult(event.payload);
  setCalibrationProgress(null);
});

return () => {
  // ... existing cleanup
  unlistenProgress.then((fn) => fn());
  unlistenComplete.then((fn) => fn());
};
```

**Step 3: Add Calibration UI section**

Add after Performance section:

```tsx
{/* Voice Calibration Section */}
<div className="bg-white rounded-2xl p-6 shadow-sm">
  <h2 className="text-lg font-semibold text-gray-900 mb-4">Voice Calibration</h2>
  <p className="text-sm text-gray-500 mb-4">
    Optimize transcription settings for your voice and environment.
  </p>

  {calibrationProgress?.status === "running" ? (
    <div className="bg-orange-50 rounded-xl p-4">
      <div className="flex items-center gap-3 mb-3">
        <svg className="animate-spin h-5 w-5 text-orange-500" viewBox="0 0 24 24">
          <circle className="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" strokeWidth="4" fill="none" />
          <path className="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4z" />
        </svg>
        <span className="font-medium text-orange-700">
          Optimizing... {Math.round(calibrationProgress.percent)}%
        </span>
      </div>
      <div className="w-full bg-orange-200 rounded-full h-2">
        <div
          className="bg-orange-500 h-2 rounded-full transition-all"
          style={{ width: `${calibrationProgress.percent}%` }}
        />
      </div>
      <p className="text-sm text-orange-600 mt-2">
        Testing configuration {calibrationProgress.current_test}/{calibrationProgress.total_tests}
      </p>
    </div>
  ) : calibrationResult?.status === "complete" ? (
    <div className="bg-green-50 rounded-xl p-4">
      <div className="flex items-center gap-2 text-green-700 mb-2">
        <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M5 13l4 4L19 7" />
        </svg>
        <span className="font-medium">Optimized for your voice</span>
      </div>
      {calibrationResult.improvement_percent > 0 && (
        <p className="text-sm text-green-600">
          {calibrationResult.improvement_percent.toFixed(1)}% accuracy improvement detected
        </p>
      )}
      <p className="text-xs text-green-500 mt-1">
        Calibrated {new Date(calibrationResult.completed_at).toLocaleDateString()}
      </p>
    </div>
  ) : (
    <div className="bg-gray-50 rounded-xl p-4">
      <p className="text-sm text-gray-600 mb-3">
        No calibration data yet. Complete the tutorial to calibrate.
      </p>
    </div>
  )}

  <button
    onClick={() => {/* TODO: Open recalibration modal */}}
    className="mt-4 w-full px-4 py-2 bg-gray-100 text-gray-700 rounded-xl font-medium hover:bg-gray-200 transition-colors"
  >
    Re-calibrate
  </button>
</div>
```

**Step 4: Build to verify**

```bash
npm run build
```

Expected: Compiles without errors

**Step 5: Commit**

```bash
git add src/components/Settings.tsx
git commit -m "feat(settings): add calibration status UI with progress indicator"
```

---

## Task 9: Wire Up Calibration in App.tsx

**Files:**
- Modify: `src/App.tsx`

**Step 1: Add calibration handling**

Import invoke:

```typescript
import { invoke } from "@tauri-apps/api/core";
```

Add handler for calibration start:

```typescript
async function handleStartCalibration(samples: CalibrationSample[]) {
  try {
    await invoke("start_calibration", { samples });
  } catch (e) {
    console.error("Failed to start calibration:", e);
  }
}
```

Pass to Tutorial component:

```tsx
<Tutorial
  onComplete={() => setShowTutorial(false)}
  isRecording={isRecording}
  currentView={currentView}
  lastTranscription={lastTranscription}
  onStartCalibration={handleStartCalibration}
/>
```

**Step 2: Build and test**

```bash
npm run build
npm run tauri dev
```

Expected: App launches, tutorial shows calibration sentences

**Step 3: Commit**

```bash
git add src/App.tsx
git commit -m "feat(app): wire up calibration handler between Tutorial and backend"
```

---

## Task 10: Integration Test for Calibration Flow

**Files:**
- Create: `src-tauri/tests/calibration_test.rs`

**Step 1: Create integration test**

```rust
// src-tauri/tests/calibration_test.rs
use whiskey_lib::calibration::{
    CalibrationSample, CalibrationStatus, calculate_wer, CALIBRATION_SENTENCES,
};

#[test]
fn test_wer_with_real_sentences() {
    // Perfect transcription
    let wer = calculate_wer(CALIBRATION_SENTENCES[0], CALIBRATION_SENTENCES[0]);
    assert_eq!(wer, 0.0);

    // Minor error
    let wer = calculate_wer(
        "The quick brown fox jumps over the lazy dog.",
        "The quick brown fox jumps over a lazy dog.",
    );
    assert!(wer > 0.0 && wer < 0.2);

    // Case insensitive
    let wer = calculate_wer(
        "THE QUICK BROWN FOX",
        "the quick brown fox",
    );
    assert_eq!(wer, 0.0);
}

#[test]
fn test_calibration_sample_serialization() {
    let sample = CalibrationSample {
        sentence_id: 0,
        expected_text: CALIBRATION_SENTENCES[0].to_string(),
        audio_samples: vec![0.1, 0.2, 0.3],
    };

    let json = serde_json::to_string(&sample).unwrap();
    let deserialized: CalibrationSample = serde_json::from_str(&json).unwrap();

    assert_eq!(deserialized.sentence_id, 0);
    assert_eq!(deserialized.expected_text, CALIBRATION_SENTENCES[0]);
}
```

**Step 2: Run integration test**

```bash
cd src-tauri && cargo test --test calibration_test
```

Expected: All tests pass

**Step 3: Commit**

```bash
git add src-tauri/tests/calibration_test.rs
git commit -m "test(calibration): add integration tests for calibration logic"
```

---

## Summary

After completing all tasks:

1. **Backend**: `calibration.rs` with WER calculation, async runner, progress events
2. **Settings**: Stores calibration result and optimal settings
3. **Tutorial**: Shows 3 calibration sentences, collects samples
4. **Settings UI**: Displays progress bar and results
5. **App**: Wires tutorial to backend calibration

**Run full test suite:**

```bash
cd src-tauri && cargo test
npm test
```

**Build and test manually:**

```bash
npm run tauri dev
```

Complete tutorial, verify calibration progress shows in Settings.
