# Voice Calibration Feature Design

**Date:** 2026-01-24
**Status:** Approved

## Overview

Add voice calibration to the onboarding tutorial that captures user voice samples and optimizes transcription settings in the background for their specific setup (microphone, environment, voice characteristics).

## Goals

1. Capture voice samples during tutorial (no extra friction)
2. Benchmark settings combinations in background
3. Auto-apply optimal settings for user
4. Show calibration progress/results in Settings

## Tutorial Flow

### Current Flow
1. Welcome → 2. Record (free-form) → 3. Transcription → 4. History → 5. Settings → 6. Complete

### New Flow
1. Welcome
2. **Voice Calibration** - Read 2-3 specific sentences
3. See Transcription (shows calibration result)
4. History
5. Settings
6. Complete

### Calibration Sentences

```
1. "The quick brown fox jumps over the lazy dog."
2. "Please call Stella and ask her to bring these things."
3. "She sells seashells by the seashore."
```

Selected because:
- Cover common phonemes
- Known ground truth for WER calculation
- Short enough to complete quickly

## Backend Architecture

### Settings to Calibrate

| Setting | Test Values | Default |
|---------|-------------|---------|
| Noise Reduction | on, off | off |
| NR Strength | 0.3, 0.5, 0.7 | 0.7 |
| Entropy Threshold | 2.4, 2.8, 3.2 | 3.2 |

### Test Matrix

- NR off: 1 × 3 entropy = 3 tests
- NR on: 3 strengths × 3 entropy = 9 tests
- **Total: 12 combinations × 3 sentences = 36 transcriptions**

### Data Structures

```rust
struct CalibrationSample {
    sentence_id: u8,           // 0, 1, 2
    expected_text: String,     // Ground truth
    audio_samples: Vec<f32>,   // Raw audio at 16kHz
}

struct CalibrationProgress {
    current_test: u8,          // 0-12
    total_tests: u8,           // 12
    current_sentence: u8,      // 0-3
    total_sentences: u8,       // 3
    percent: f32,              // 0-100
    status: CalibrationStatus,
}

enum CalibrationStatus {
    Pending,
    Running,
    Complete,
    Failed(String),
}

struct CalibrationResult {
    completed_at: DateTime<Utc>,
    samples_used: u8,
    best_settings: OptimalSettings,
    baseline_wer: f32,         // WER with default settings
    optimized_wer: f32,        // WER with best settings
    improvement_percent: f32,  // How much better
}

struct OptimalSettings {
    noise_reduction_enabled: bool,
    noise_reduction_strength: f32,
    entropy_threshold: f32,
}
```

### Tauri Commands

```rust
#[tauri::command]
async fn start_calibration(recordings: Vec<CalibrationSample>) -> Result<(), String>

#[tauri::command]
fn get_calibration_status() -> CalibrationProgress

#[tauri::command]
fn get_calibration_result() -> Option<CalibrationResult>
```

### Event Stream

```rust
// Emit after each transcription completes
app.emit("calibration-progress", CalibrationProgress { ... });

// Emit when calibration finishes
app.emit("calibration-complete", CalibrationResult { ... });
```

## Frontend Components

### Tutorial.tsx Changes

1. Add new step type `"calibrate"` with sentence display
2. Capture audio for each sentence
3. Show immediate transcription feedback
4. Save recordings and call `start_calibration` on step completion
5. Continue tutorial without waiting for calibration

### Settings.tsx Changes

Add "Voice Calibration" section:

```
┌─────────────────────────────────────────────────┐
│  Voice Calibration                              │
│                                                 │
│  ┌─────────────────────────────────────────┐   │
│  │ ✓ Optimized for your voice              │   │
│  │   2% accuracy improvement detected       │   │
│  │   Calibrated Jan 24, 2026               │   │
│  └─────────────────────────────────────────┘   │
│                                                 │
│  [Re-calibrate]                                 │
└─────────────────────────────────────────────────┘
```

**States:**

| State | Display |
|-------|---------|
| Not started | "Calibration available" + [Calibrate Now] button |
| Running | Spinner + progress bar + "Optimizing... 45%" |
| Complete | Checkmark + improvement % + date |
| Failed | Warning icon + error message + [Retry] button |

## Progress Calculation

```
percent = (completed_transcriptions / total_transcriptions) * 100
        = ((current_test - 1) * 3 + current_sentence) / 36 * 100
```

Display format:
- Progress bar showing percent
- Text: "Testing configuration {current_test}/12..."

## File Changes

### Frontend
- `src/components/Tutorial.tsx` - Add calibration step
- `src/components/Settings.tsx` - Add calibration status section

### Backend
- `src-tauri/src/calibration.rs` - New module for calibration logic
- `src-tauri/src/settings.rs` - Add calibration result storage
- `src-tauri/src/lib.rs` - Register new commands

## Implementation Order

1. Create `calibration.rs` with data structures and async calibration logic
2. Add Tauri commands for start/status/result
3. Update `Tutorial.tsx` with calibration sentences step
4. Update `Settings.tsx` with calibration status UI
5. Add event listeners for progress updates
6. Write tests for calibration logic

## Success Criteria

- [ ] User reads 3 sentences during tutorial
- [ ] Calibration runs in background without blocking
- [ ] Progress shows in Settings (0-100%)
- [ ] Best settings auto-applied on completion
- [ ] User can re-calibrate anytime from Settings
- [ ] WER improvement is calculated and displayed
