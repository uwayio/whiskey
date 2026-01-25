# Whiskey v1.0 Launch Features Design

*Created: January 25, 2026*

## Overview

This document outlines the feature set for Whiskey v1.0 launch readiness, based on competitor analysis and prioritization for a 2-3 week timeline.

### Goals
- Polish existing features for App Store launch
- Add competitive parity features (vocabulary UI)
- Highlight unique differentiator (voice calibration)
- Defer complex features (App-Aware Settings) to v1.1

### Release Plan

| Release | Timeline | Features |
|---------|----------|----------|
| **v1.0** | 2-3 weeks | Model labels, calibration prominence, custom vocabulary UI, polish |
| **v1.1** | +1 month | App-Aware Settings (Power Mode) |

---

## Feature 1: Model Speed/Accuracy Labels

### Problem
Users see technical model names (tiny, base, small, medium, large) with file sizes but don't understand performance tradeoffs.

### Solution
Add descriptive labels to model selector.

### Labels

| Model | Size | Label |
|-------|------|-------|
| tiny | 39M | "Fastest • Quick notes" |
| base | 74M | "Fast • Casual dictation" |
| small | 244M | "Balanced • General use" |
| medium | 769M | "Accurate • Recommended" |
| large | 1.5GB | "Most Accurate • Slower" |

### Implementation
1. Update `Settings.tsx` model dropdown to show labels
2. Change default `whisper_model` from "small" to "medium" in `settings.rs`

### Effort
1-2 hours

---

## Feature 2: Calibration Prominence

### Problem
Voice calibration is a unique differentiator (no competitor has it) but isn't prominently featured.

### Solution
Emphasize calibration in onboarding and make recalibration accessible.

### Onboarding Changes
- Highlight calibration as a key tutorial step
- Add copy: "Whiskey learns your voice — no other dictation app does this"
- Show results after calibration: "Optimized! Accuracy improved by X%"

### Settings Changes
- "Recalibrate Voice" button clearly visible
- Display last calibration date and improvement percentage
- Helper text: "Recalibrate if you changed microphones or environment"

### Design Principles
- No automatic prompts (user-initiated only)
- Celebrate the result (show improvement percentage)

### Implementation
1. Update `Tutorial.tsx` copy and flow
2. Ensure `Settings.tsx` has clear recalibration access
3. Display stored `calibration_result` (date, baseline WER, improvement %)

### Effort
2-4 hours

---

## Feature 3: Custom Vocabulary UI

### Problem
Whiskey has `custom_vocabulary` backend support but no UI. Competitors (VoiceInk, Superwhisper) offer personal dictionaries with auto-replacement.

### Solution
Full vocabulary management with editable presets.

### Navigation
New "Vocabulary" section in sidebar (not buried in Settings).

```
┌──────────────┐
│ 🎙 Dictate   │
├──────────────┤
│ 📖 Vocabulary│  ← NEW
├──────────────┤
│ 📜 History   │
├──────────────┤
│ ⚙️ Settings  │
└──────────────┘
```

### Data Structure

```rust
struct VocabularyEntry {
    term: String,              // Word/phrase to recognize
    replacement: Option<String>, // Optional: auto-replace with this
    category: String,          // "people", "work", "technical", etc.
    is_user_modified: bool,    // Track if user edited a preset term
}

struct VocabularySettings {
    entries: Vec<VocabularyEntry>,
    enabled_categories: Vec<String>,
}
```

### Categories

| Category | Description | Default Terms |
|----------|-------------|---------------|
| **People** | Names of contacts | Empty (user adds) |
| **Technical** | Programming terms | API, GitHub, JSON, OAuth, regex, localhost, npm, async |
| **Medical** | Healthcare terminology | diagnosis, prognosis, hypertension, cardiovascular, mg, mL |
| **Legal** | Legal terms | plaintiff, defendant, litigation, jurisdiction, affidavit |
| **Business** | Corporate jargon | ROI, KPI, stakeholder, deliverable, Q1-Q4, YoY |
| **Custom** | User's own category | Empty |

### UI Layout

```
┌─────────────────────────────────────────────────────────┐
│ Vocabulary                                  [+ Add Term]│
├─────────────────────────────────────────────────────────┤
│ Categories                                              │
│ [People ✓] [Technical ✓] [Medical] [Legal] [Business]   │
│ [Custom ✓]                                              │
├─────────────────────────────────────────────────────────┤
│ People (3 terms)                        [Reset] [▼]     │
│ ┌─────────────────────────────────────────────────────┐ │
│ │ Sarah       →  (none)                         [×]   │ │
│ │ Mike        →  Mike                           [×]   │ │
│ │ Dr. Chen    →  Dr. Chen                       [×]   │ │
│ └─────────────────────────────────────────────────────┘ │
│                                                         │
│ Technical (12 terms)                    [Reset] [▼]     │
│ ┌─────────────────────────────────────────────────────┐ │
│ │ API         →  API                            [×]   │ │
│ │ GitHub      →  GitHub                         [×]   │ │
│ │ mycompany   →  MyCompany       (user added)   [×]   │ │
│ └─────────────────────────────────────────────────────┘ │
└─────────────────────────────────────────────────────────┘
```

### Add Term Modal

```
┌────────────────────────────────┐
│ Add Term                       │
├────────────────────────────────┤
│ Word/Phrase:  [          ]     │
│ Replace with: [          ]     │
│ (optional - for auto-correct)  │
│                                │
│ Category:     [People     ▼]   │
│                                │
│        [Cancel]  [Add]         │
└────────────────────────────────┘
```

### Auto-Replacement Logic

**Pipeline:**
```
Audio → Whisper → [Auto-Replace] → [AI Enhance] → Clipboard
```

**Matching Rules:**
1. Case-insensitive matching — "mike", "Mike", "MIKE" all match
2. Word boundary aware — "Mike" doesn't replace "microphone"
3. Longest match first — "Dr. Chen" replaces before "Chen"
4. Only enabled categories apply

**Examples:**

| Whisper Output | Rule | Result |
|----------------|------|--------|
| "call mike later" | mike → Mike | "call Mike later" |
| "send it to dr chen" | dr chen → Dr. Chen | "send it to Dr. Chen" |
| "btw I'm running late" | btw → by the way | "by the way I'm running late" |

### Preset Behavior
- Presets are editable starting templates (not locked)
- Users can edit/delete any term including preset terms
- [Reset] button restores category to bundled defaults
- Track `is_user_modified` to show which terms user changed

### How Terms Improve Recognition

Terms feed into Whisper's `initial_prompt` parameter:
```
"This is a clear voice dictation transcription.
This transcript may include these terms: Sarah, Mike, Dr. Chen, API, GitHub..."
```

This biases the decoder toward recognizing these words. Post-transcription replacement then ensures correct casing/formatting.

### Migration
Existing `custom_vocabulary: Vec<String>` entries become `VocabularyEntry` with:
- `category: "custom"`
- `replacement: None`
- `is_user_modified: true`

### Implementation

**Backend (settings.rs, text_cleanup.rs):**
1. New `VocabularyEntry` and `VocabularySettings` structs
2. Migration logic for existing settings
3. Auto-replacement function in text_cleanup.rs
4. Bundled preset JSON files

**Frontend (new Vocabulary.tsx):**
1. New sidebar section
2. Category chips with toggle
3. Term list with edit/delete
4. Add term modal
5. Reset button per category

### Effort
8-12 hours total

---

## Implementation Order

1. **Model Labels** (1-2 hrs) — Quick win, ship first
2. **Calibration Prominence** (2-4 hrs) — Copy and UI tweaks
3. **Custom Vocabulary Backend** (3-4 hrs) — Data structures, migration, replacement logic
4. **Custom Vocabulary Frontend** (4-6 hrs) — New Vocabulary page
5. **General Polish** (4-6 hrs) — Testing, edge cases, copy refinement

---

## Future Backlog

### v1.1: App-Aware Settings (Power Mode)
Detect frontmost app, auto-switch vocabulary/settings:
- Slack → casual tone
- VS Code → technical vocabulary
- Email → formal tone

### Future: Hardware-Based Model Recommendations
Detect Apple Silicon chip and RAM, recommend optimal model.

### Future: WhisperBiasing Integration
TCPGen integration for ~20% improvement on custom vocabulary recognition.
- Research: https://github.com/BriansIDP/WhisperBiasing
- Paper: https://arxiv.org/abs/2410.18363

---

## References

### Competitor Research
- [VoiceInk](https://tryvoiceink.com) — Personal dictionary, auto-replacements
- [Superwhisper](https://superwhisper.com) — Custom vocabulary, named model tiers
- [Wispr Flow](https://wisprflow.ai) — Learning vocabulary, cloud-based

### Technical References
- [whisper.cpp hotwords issue](https://github.com/ggml-org/whisper.cpp/issues/1979)
- [WhisperBiasing paper](https://arxiv.org/abs/2410.18363)
- [Whisper initial prompt](https://platform.openai.com/docs/guides/speech-to-text)
