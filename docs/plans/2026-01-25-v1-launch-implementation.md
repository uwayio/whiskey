# Whiskey v1.0 Launch Features Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Implement v1.0 launch features: model labels, calibration prominence, and custom vocabulary UI.

**Architecture:** Three independent features that can be implemented in any order. Model labels is UI-only. Calibration prominence is mostly copy changes. Custom vocabulary requires backend data structure changes, new Tauri commands, and a new React component.

**Tech Stack:** Rust (Tauri backend), TypeScript/React (frontend), Tailwind CSS

---

## Task 1: Model Speed/Accuracy Labels

Add descriptive labels to help users understand model tradeoffs. Change default from "small" to "medium".

**Files:**
- Modify: `src-tauri/src/settings.rs:89` (change default)
- Modify: `src-tauri/src/settings.rs:264` (update test)
- Modify: `src/components/Settings.tsx` (add labels to UI)

### Step 1: Update default model in backend

Edit `src-tauri/src/settings.rs` line 89:

```rust
// Change from:
whisper_model: "small".to_string(),  // Better accuracy: ~5-7% WER vs ~8-10% for base
// To:
whisper_model: "medium".to_string(),  // Recommended: good accuracy with reasonable speed
```

### Step 2: Update test expectation

Edit `src-tauri/src/settings.rs` line 264:

```rust
// Change from:
assert_eq!(settings.whisper_model, "small");
// To:
assert_eq!(settings.whisper_model, "medium");
```

### Step 3: Run tests to verify

Run: `cd src-tauri && cargo test test_default_settings`

Expected: PASS

### Step 4: Add model labels constant to Settings.tsx

Add after line 103 (after HOTKEY_PRESETS):

```typescript
// Model labels with speed/accuracy descriptions
const MODEL_LABELS: Record<string, { label: string; description: string }> = {
  tiny: { label: "Tiny", description: "Fastest • Quick notes" },
  base: { label: "Base", description: "Fast • Casual dictation" },
  small: { label: "Small", description: "Balanced • General use" },
  medium: { label: "Medium", description: "Accurate • Recommended" },
  large: { label: "Large", description: "Most Accurate • Slower" },
};
```

### Step 5: Update model selector UI

Find the model selector dropdown in Settings.tsx (search for `whisper_model`) and update to show labels. Replace the simple select with descriptive options:

```tsx
<select
  value={settings.whisper_model}
  onChange={(e) => handleSettingChange("whisper_model", e.target.value)}
  className="w-full px-3 py-2 border border-gray-200 rounded-lg focus:outline-none focus:ring-2 focus:ring-orange-500"
>
  {Object.entries(MODEL_LABELS).map(([value, { label, description }]) => (
    <option key={value} value={value}>
      {label} — {description}
    </option>
  ))}
</select>
```

### Step 6: Run frontend and verify visually

Run: `npm run tauri dev`

Expected: Model dropdown shows "Medium — Accurate • Recommended" as default, all models have descriptive labels.

### Step 7: Commit

```bash
git add src-tauri/src/settings.rs src/components/Settings.tsx
git commit -m "$(cat <<'EOF'
feat(settings): add model speed/accuracy labels

- Change default model from small to medium (better accuracy)
- Add descriptive labels: "Fastest • Quick notes" through "Most Accurate • Slower"
- Help users understand model tradeoffs

Generated with [Claude Code](https://claude.ai/code)
via [Happy](https://happy.engineering)

Co-Authored-By: Claude <noreply@anthropic.com>
Co-Authored-By: Happy <yesreply@happy.engineering>
EOF
)"
```

---

## Task 2: Calibration Prominence

Emphasize voice calibration in onboarding and make recalibration accessible from Settings.

**Files:**
- Modify: `src/components/Tutorial.tsx` (update copy)
- Modify: `src/components/Settings.tsx` (ensure recalibration section is prominent)

### Step 1: Update welcome step copy

Edit `src/components/Tutorial.tsx`, find the welcome step (around line 28-32) and update:

```typescript
{
  id: "welcome",
  title: "Welcome to Whiskey!",
  description: "Let's optimize Whiskey for your unique voice — something no other dictation app does.",
},
```

### Step 2: Update calibration complete step

Find the "Calibration Complete!" step and update:

```typescript
{
  id: "transcription",
  title: "Calibration Complete!",
  description: "Whiskey is now tuned to your voice. You'll see accuracy improvements immediately. You can recalibrate anytime in Settings if you change microphones.",
  targetSelector: "[data-tutorial='transcription-area']",
},
```

### Step 3: Verify Settings has recalibration section

Check `src/components/Settings.tsx` for existing calibration UI. It should show:
- Last calibration date
- Improvement percentage
- "Recalibrate" button

If missing or not prominent, add a dedicated section near the top of settings.

### Step 4: Run and verify tutorial flow

Run: `npm run tauri dev`

Reset tutorial: Open browser console, run `localStorage.removeItem('whiskey_tutorial_complete')`, reload.

Expected: Updated copy emphasizes uniqueness and recalibration availability.

### Step 5: Commit

```bash
git add src/components/Tutorial.tsx src/components/Settings.tsx
git commit -m "$(cat <<'EOF'
feat(tutorial): emphasize voice calibration as unique differentiator

- Update welcome copy: "something no other dictation app does"
- Update calibration complete copy with recalibration guidance
- Ensure Settings has prominent recalibration section

Generated with [Claude Code](https://claude.ai/code)
via [Happy](https://happy.engineering)

Co-Authored-By: Claude <noreply@anthropic.com>
Co-Authored-By: Happy <yesreply@happy.engineering>
EOF
)"
```

---

## Task 3: Custom Vocabulary Backend - Data Structures

Create the new vocabulary data structures in Rust.

**Files:**
- Create: `src-tauri/src/vocabulary.rs`
- Modify: `src-tauri/src/lib.rs` (add module)

### Step 1: Create vocabulary.rs with data structures

Create `src-tauri/src/vocabulary.rs`:

```rust
//! Custom vocabulary management for improved transcription accuracy
//! Supports terms, auto-replacement rules, and category presets

use serde::{Deserialize, Serialize};

/// A single vocabulary entry with optional auto-replacement
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct VocabularyEntry {
    /// The word or phrase to recognize
    pub term: String,
    /// Optional replacement text (for auto-correction)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replacement: Option<String>,
    /// Category this term belongs to
    pub category: String,
    /// Whether user has modified this from a preset
    #[serde(default)]
    pub is_user_modified: bool,
}

impl VocabularyEntry {
    pub fn new(term: impl Into<String>, category: impl Into<String>) -> Self {
        Self {
            term: term.into(),
            replacement: None,
            category: category.into(),
            is_user_modified: false,
        }
    }

    pub fn with_replacement(mut self, replacement: impl Into<String>) -> Self {
        self.replacement = Some(replacement.into());
        self
    }

    pub fn user_modified(mut self) -> Self {
        self.is_user_modified = true;
        self
    }
}

/// All vocabulary settings
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct VocabularySettings {
    /// All vocabulary entries
    pub entries: Vec<VocabularyEntry>,
    /// Which categories are currently enabled
    pub enabled_categories: Vec<String>,
}

/// Available preset categories
pub const CATEGORIES: &[&str] = &["people", "technical", "medical", "legal", "business", "custom"];

/// Get default preset terms for a category
pub fn get_preset_terms(category: &str) -> Vec<VocabularyEntry> {
    match category {
        "technical" => vec![
            VocabularyEntry::new("API", "technical").with_replacement("API"),
            VocabularyEntry::new("GitHub", "technical").with_replacement("GitHub"),
            VocabularyEntry::new("JSON", "technical").with_replacement("JSON"),
            VocabularyEntry::new("OAuth", "technical").with_replacement("OAuth"),
            VocabularyEntry::new("regex", "technical").with_replacement("regex"),
            VocabularyEntry::new("localhost", "technical").with_replacement("localhost"),
            VocabularyEntry::new("npm", "technical").with_replacement("npm"),
            VocabularyEntry::new("async", "technical").with_replacement("async"),
            VocabularyEntry::new("TypeScript", "technical").with_replacement("TypeScript"),
            VocabularyEntry::new("React", "technical").with_replacement("React"),
        ],
        "medical" => vec![
            VocabularyEntry::new("diagnosis", "medical"),
            VocabularyEntry::new("prognosis", "medical"),
            VocabularyEntry::new("hypertension", "medical"),
            VocabularyEntry::new("cardiovascular", "medical"),
            VocabularyEntry::new("mg", "medical").with_replacement("mg"),
            VocabularyEntry::new("mL", "medical").with_replacement("mL"),
        ],
        "legal" => vec![
            VocabularyEntry::new("plaintiff", "legal"),
            VocabularyEntry::new("defendant", "legal"),
            VocabularyEntry::new("litigation", "legal"),
            VocabularyEntry::new("jurisdiction", "legal"),
            VocabularyEntry::new("affidavit", "legal"),
        ],
        "business" => vec![
            VocabularyEntry::new("ROI", "business").with_replacement("ROI"),
            VocabularyEntry::new("KPI", "business").with_replacement("KPI"),
            VocabularyEntry::new("stakeholder", "business"),
            VocabularyEntry::new("deliverable", "business"),
            VocabularyEntry::new("Q1", "business").with_replacement("Q1"),
            VocabularyEntry::new("Q2", "business").with_replacement("Q2"),
            VocabularyEntry::new("Q3", "business").with_replacement("Q3"),
            VocabularyEntry::new("Q4", "business").with_replacement("Q4"),
            VocabularyEntry::new("YoY", "business").with_replacement("YoY"),
        ],
        // "people" and "custom" start empty - user adds their own
        _ => vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vocabulary_entry_new() {
        let entry = VocabularyEntry::new("API", "technical");
        assert_eq!(entry.term, "API");
        assert_eq!(entry.category, "technical");
        assert!(entry.replacement.is_none());
        assert!(!entry.is_user_modified);
    }

    #[test]
    fn test_vocabulary_entry_with_replacement() {
        let entry = VocabularyEntry::new("api", "technical").with_replacement("API");
        assert_eq!(entry.term, "api");
        assert_eq!(entry.replacement, Some("API".to_string()));
    }

    #[test]
    fn test_vocabulary_entry_user_modified() {
        let entry = VocabularyEntry::new("MyTerm", "custom").user_modified();
        assert!(entry.is_user_modified);
    }

    #[test]
    fn test_get_preset_terms_technical() {
        let terms = get_preset_terms("technical");
        assert!(!terms.is_empty());
        assert!(terms.iter().any(|e| e.term == "API"));
        assert!(terms.iter().any(|e| e.term == "GitHub"));
    }

    #[test]
    fn test_get_preset_terms_empty_categories() {
        let people = get_preset_terms("people");
        assert!(people.is_empty());

        let custom = get_preset_terms("custom");
        assert!(custom.is_empty());
    }

    #[test]
    fn test_vocabulary_settings_default() {
        let settings = VocabularySettings::default();
        assert!(settings.entries.is_empty());
        assert!(settings.enabled_categories.is_empty());
    }

    #[test]
    fn test_vocabulary_entry_serialization() {
        let entry = VocabularyEntry::new("test", "custom").with_replacement("Test");
        let json = serde_json::to_string(&entry).unwrap();
        assert!(json.contains("\"term\":\"test\""));
        assert!(json.contains("\"replacement\":\"Test\""));

        let restored: VocabularyEntry = serde_json::from_str(&json).unwrap();
        assert_eq!(entry, restored);
    }
}
```

### Step 2: Add module to lib.rs

Edit `src-tauri/src/lib.rs`, add near the top with other module declarations:

```rust
mod vocabulary;
```

### Step 3: Run tests

Run: `cd src-tauri && cargo test vocabulary`

Expected: All vocabulary tests pass.

### Step 4: Commit

```bash
git add src-tauri/src/vocabulary.rs src-tauri/src/lib.rs
git commit -m "$(cat <<'EOF'
feat(vocabulary): add data structures for custom vocabulary

- VocabularyEntry with term, replacement, category, is_user_modified
- VocabularySettings to store entries and enabled categories
- Preset terms for technical, medical, legal, business categories
- People and custom categories start empty for user content

Generated with [Claude Code](https://claude.ai/code)
via [Happy](https://happy.engineering)

Co-Authored-By: Claude <noreply@anthropic.com>
Co-Authored-By: Happy <yesreply@happy.engineering>
EOF
)"
```

---

## Task 4: Custom Vocabulary Backend - Auto-Replacement

Add auto-replacement logic to text_cleanup.rs.

**Files:**
- Modify: `src-tauri/src/text_cleanup.rs`
- Modify: `src-tauri/src/vocabulary.rs` (if needed)

### Step 1: Write failing test for apply_replacements

Add to `src-tauri/src/text_cleanup.rs` at the end of the tests module:

```rust
#[test]
fn test_apply_replacements_simple() {
    use crate::vocabulary::VocabularyEntry;

    let entries = vec![
        VocabularyEntry::new("mike", "people").with_replacement("Mike"),
    ];
    let result = apply_vocabulary_replacements("call mike later", &entries);
    assert_eq!(result, "call Mike later");
}

#[test]
fn test_apply_replacements_case_insensitive() {
    use crate::vocabulary::VocabularyEntry;

    let entries = vec![
        VocabularyEntry::new("api", "technical").with_replacement("API"),
    ];
    assert_eq!(apply_vocabulary_replacements("the api is down", &entries), "the API is down");
    assert_eq!(apply_vocabulary_replacements("the API is down", &entries), "the API is down");
    assert_eq!(apply_vocabulary_replacements("the Api is down", &entries), "the API is down");
}

#[test]
fn test_apply_replacements_word_boundary() {
    use crate::vocabulary::VocabularyEntry;

    let entries = vec![
        VocabularyEntry::new("mike", "people").with_replacement("Mike"),
    ];
    // Should NOT replace "mike" inside "microphone"
    assert_eq!(apply_vocabulary_replacements("check the microphone", &entries), "check the microphone");
}

#[test]
fn test_apply_replacements_longest_first() {
    use crate::vocabulary::VocabularyEntry;

    let entries = vec![
        VocabularyEntry::new("dr chen", "people").with_replacement("Dr. Chen"),
        VocabularyEntry::new("chen", "people").with_replacement("Chen"),
    ];
    let result = apply_vocabulary_replacements("call dr chen", &entries);
    assert_eq!(result, "call Dr. Chen");
}

#[test]
fn test_apply_replacements_no_replacement_field() {
    use crate::vocabulary::VocabularyEntry;

    // Entry without replacement should not modify text
    let entries = vec![
        VocabularyEntry::new("kubernetes", "technical"),
    ];
    let result = apply_vocabulary_replacements("deploy to kubernetes", &entries);
    assert_eq!(result, "deploy to kubernetes");
}

#[test]
fn test_apply_replacements_empty() {
    let entries: Vec<crate::vocabulary::VocabularyEntry> = vec![];
    assert_eq!(apply_vocabulary_replacements("hello world", &entries), "hello world");
}
```

### Step 2: Run test to verify it fails

Run: `cd src-tauri && cargo test test_apply_replacements`

Expected: FAIL - function `apply_vocabulary_replacements` not found

### Step 3: Implement apply_vocabulary_replacements

Add to `src-tauri/src/text_cleanup.rs` before the tests module:

```rust
use crate::vocabulary::VocabularyEntry;

/// Apply vocabulary-based auto-replacements to text
/// - Case-insensitive matching
/// - Word boundary aware (won't replace "mike" in "microphone")
/// - Longest match first (to handle "Dr. Chen" before "Chen")
pub fn apply_vocabulary_replacements(text: &str, entries: &[VocabularyEntry]) -> String {
    if entries.is_empty() {
        return text.to_string();
    }

    // Filter to entries with replacements and sort by term length (longest first)
    let mut sorted_entries: Vec<_> = entries
        .iter()
        .filter(|e| e.replacement.is_some())
        .collect();
    sorted_entries.sort_by(|a, b| b.term.len().cmp(&a.term.len()));

    let mut result = text.to_string();

    for entry in sorted_entries {
        if let Some(replacement) = &entry.replacement {
            // Build case-insensitive word boundary regex
            let pattern = format!(r"(?i)\b{}\b", regex::escape(&entry.term));
            if let Ok(re) = Regex::new(&pattern) {
                result = re.replace_all(&result, replacement.as_str()).to_string();
            }
        }
    }

    result
}
```

### Step 4: Run tests to verify they pass

Run: `cd src-tauri && cargo test test_apply_replacements`

Expected: All tests PASS

### Step 5: Update post_process_full to accept vocabulary

Update the function signature and add vocabulary replacement step:

```rust
/// Apply all enabled post-processing with explicit control over each feature
/// Processing order: vocabulary replacements -> self-corrections -> fillers -> repetitions
pub fn post_process_with_vocabulary(
    text: &str,
    remove_fillers: bool,
    remove_reps: bool,
    remove_corrections: bool,
    vocabulary_entries: &[VocabularyEntry],
) -> String {
    let mut result = text.to_string();

    // Apply vocabulary replacements first
    result = apply_vocabulary_replacements(&result, vocabulary_entries);

    // Remove self-corrections
    if remove_corrections {
        result = remove_self_corrections(&result);
    }

    if remove_fillers {
        result = remove_filler_words(&result);
    }

    if remove_reps {
        result = remove_repetitions(&result);
    }

    result
}
```

### Step 6: Add integration test

```rust
#[test]
fn test_post_process_with_vocabulary() {
    use crate::vocabulary::VocabularyEntry;

    let entries = vec![
        VocabularyEntry::new("mike", "people").with_replacement("Mike"),
        VocabularyEntry::new("api", "technical").with_replacement("API"),
    ];

    let text = "um so mike said the api is down";
    let result = post_process_with_vocabulary(text, true, false, false, &entries);

    // Vocabulary replacements applied
    assert!(result.contains("Mike"));
    assert!(result.contains("API"));
    // Fillers removed
    assert!(!result.contains("um"));
    assert!(!result.contains("so"));
}
```

### Step 7: Run all text_cleanup tests

Run: `cd src-tauri && cargo test text_cleanup`

Expected: All tests PASS

### Step 8: Commit

```bash
git add src-tauri/src/text_cleanup.rs
git commit -m "$(cat <<'EOF'
feat(text_cleanup): add vocabulary auto-replacement

- apply_vocabulary_replacements: case-insensitive, word-boundary aware
- Longest match first to handle "Dr. Chen" before "Chen"
- post_process_with_vocabulary integrates into cleanup pipeline
- Comprehensive test coverage

Generated with [Claude Code](https://claude.ai/code)
via [Happy](https://happy.engineering)

Co-Authored-By: Claude <noreply@anthropic.com>
Co-Authored-By: Happy <yesreply@happy.engineering>
EOF
)"
```

---

## Task 5: Custom Vocabulary Backend - Settings Integration

Integrate vocabulary settings with the main settings system.

**Files:**
- Modify: `src-tauri/src/settings.rs`
- Modify: `src-tauri/src/vocabulary.rs`

### Step 1: Add vocabulary_settings field to Settings struct

Edit `src-tauri/src/settings.rs`, add to the Settings struct:

```rust
use crate::vocabulary::VocabularySettings;

// In the Settings struct, add after custom_vocabulary field:
/// New vocabulary system with categories and auto-replacement
#[serde(default)]
pub vocabulary_settings: VocabularySettings,
```

### Step 2: Update Default impl

In the `impl Default for Settings`, add:

```rust
vocabulary_settings: VocabularySettings::default(),
```

### Step 3: Add migration from old custom_vocabulary

Add a method to Settings to migrate old data:

```rust
/// Migrate old custom_vocabulary Vec<String> to new VocabularySettings
pub fn migrate_vocabulary(&mut self) {
    use crate::vocabulary::VocabularyEntry;

    if !self.custom_vocabulary.is_empty() && self.vocabulary_settings.entries.is_empty() {
        // Migrate old entries to new system
        for term in &self.custom_vocabulary {
            self.vocabulary_settings.entries.push(
                VocabularyEntry::new(term.clone(), "custom").user_modified()
            );
        }
        // Enable custom category
        if !self.vocabulary_settings.enabled_categories.contains(&"custom".to_string()) {
            self.vocabulary_settings.enabled_categories.push("custom".to_string());
        }
    }
}
```

### Step 4: Call migration in load()

In the `load()` method, after loading from JSON:

```rust
pub fn load(&mut self) -> Result<()> {
    // ... existing code ...

    // Migrate old vocabulary format if needed
    self.migrate_vocabulary();

    // ... rest of existing code ...
}
```

### Step 5: Update build_initial_prompt to use new system

Update the `build_initial_prompt` method:

```rust
pub fn build_initial_prompt(&self) -> Option<String> {
    const DEFAULT_PROMPT: &str = "This is a clear voice dictation transcription.";

    // Collect terms from enabled categories
    let terms: Vec<&str> = self.vocabulary_settings.entries
        .iter()
        .filter(|e| self.vocabulary_settings.enabled_categories.contains(&e.category))
        .map(|e| e.term.as_str())
        .collect();

    // Also include legacy custom_vocabulary for backwards compatibility
    let legacy_terms: Vec<&str> = self.custom_vocabulary.iter().map(|s| s.as_str()).collect();

    let all_terms: Vec<&str> = terms.into_iter().chain(legacy_terms).collect();

    if all_terms.is_empty() {
        return Some(DEFAULT_PROMPT.to_string());
    }

    let vocab_list = all_terms.join(", ");
    Some(format!(
        "{} This transcript may include these terms: {}.",
        DEFAULT_PROMPT,
        vocab_list
    ))
}
```

### Step 6: Add tests

```rust
#[test]
fn test_vocabulary_settings_default() {
    let settings = Settings::default();
    assert!(settings.vocabulary_settings.entries.is_empty());
    assert!(settings.vocabulary_settings.enabled_categories.is_empty());
}

#[test]
fn test_migrate_vocabulary() {
    let mut settings = Settings::default();
    settings.custom_vocabulary = vec!["OldTerm".to_string(), "AnotherTerm".to_string()];

    settings.migrate_vocabulary();

    assert_eq!(settings.vocabulary_settings.entries.len(), 2);
    assert!(settings.vocabulary_settings.entries.iter().any(|e| e.term == "OldTerm"));
    assert!(settings.vocabulary_settings.enabled_categories.contains(&"custom".to_string()));
}

#[test]
fn test_build_initial_prompt_with_vocabulary_settings() {
    use crate::vocabulary::VocabularyEntry;

    let mut settings = Settings::default();
    settings.vocabulary_settings.entries = vec![
        VocabularyEntry::new("TestTerm", "technical"),
    ];
    settings.vocabulary_settings.enabled_categories = vec!["technical".to_string()];

    let prompt = settings.build_initial_prompt().unwrap();
    assert!(prompt.contains("TestTerm"));
}
```

### Step 7: Run tests

Run: `cd src-tauri && cargo test settings`

Expected: All tests PASS

### Step 8: Commit

```bash
git add src-tauri/src/settings.rs src-tauri/src/vocabulary.rs
git commit -m "$(cat <<'EOF'
feat(settings): integrate vocabulary settings with migration

- Add vocabulary_settings field to Settings struct
- Migrate old custom_vocabulary to new system on load
- Update build_initial_prompt to use enabled categories
- Backwards compatible with existing settings files

Generated with [Claude Code](https://claude.ai/code)
via [Happy](https://happy.engineering)

Co-Authored-By: Claude <noreply@anthropic.com>
Co-Authored-By: Happy <yesreply@happy.engineering>
EOF
)"
```

---

## Task 6: Custom Vocabulary Backend - Tauri Commands

Add Tauri commands for vocabulary management.

**Files:**
- Modify: `src-tauri/src/lib.rs`

### Step 1: Add vocabulary Tauri commands

Add to `src-tauri/src/lib.rs`:

```rust
use vocabulary::{VocabularyEntry, VocabularySettings, CATEGORIES, get_preset_terms};

#[tauri::command]
fn get_vocabulary_settings(state: tauri::State<'_, AppState>) -> Result<VocabularySettings, String> {
    let settings = state.settings.lock().map_err(|e| e.to_string())?;
    Ok(settings.vocabulary_settings.clone())
}

#[tauri::command]
fn save_vocabulary_settings(
    vocabulary: VocabularySettings,
    state: tauri::State<'_, AppState>,
) -> Result<(), String> {
    let mut settings = state.settings.lock().map_err(|e| e.to_string())?;
    settings.vocabulary_settings = vocabulary;
    settings.save().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn get_vocabulary_categories() -> Vec<&'static str> {
    CATEGORIES.to_vec()
}

#[tauri::command]
fn get_vocabulary_presets(category: String) -> Vec<VocabularyEntry> {
    get_preset_terms(&category)
}

#[tauri::command]
fn add_vocabulary_entry(
    entry: VocabularyEntry,
    state: tauri::State<'_, AppState>,
) -> Result<(), String> {
    let mut settings = state.settings.lock().map_err(|e| e.to_string())?;
    settings.vocabulary_settings.entries.push(entry);
    settings.save().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn remove_vocabulary_entry(
    term: String,
    category: String,
    state: tauri::State<'_, AppState>,
) -> Result<(), String> {
    let mut settings = state.settings.lock().map_err(|e| e.to_string())?;
    settings.vocabulary_settings.entries.retain(|e| !(e.term == term && e.category == category));
    settings.save().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn toggle_vocabulary_category(
    category: String,
    enabled: bool,
    state: tauri::State<'_, AppState>,
) -> Result<(), String> {
    let mut settings = state.settings.lock().map_err(|e| e.to_string())?;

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
fn reset_vocabulary_category(
    category: String,
    state: tauri::State<'_, AppState>,
) -> Result<(), String> {
    let mut settings = state.settings.lock().map_err(|e| e.to_string())?;

    // Remove all entries in this category
    settings.vocabulary_settings.entries.retain(|e| e.category != category);

    // Add back preset entries
    let presets = get_preset_terms(&category);
    settings.vocabulary_settings.entries.extend(presets);

    settings.save().map_err(|e| e.to_string())?;
    Ok(())
}
```

### Step 2: Register commands in the handler

Find the `.invoke_handler(tauri::generate_handler![...])` section and add the new commands:

```rust
get_vocabulary_settings,
save_vocabulary_settings,
get_vocabulary_categories,
get_vocabulary_presets,
add_vocabulary_entry,
remove_vocabulary_entry,
toggle_vocabulary_category,
reset_vocabulary_category,
```

### Step 3: Build to verify

Run: `cd src-tauri && cargo build`

Expected: Compiles without errors

### Step 4: Commit

```bash
git add src-tauri/src/lib.rs
git commit -m "$(cat <<'EOF'
feat(lib): add Tauri commands for vocabulary management

Commands added:
- get_vocabulary_settings / save_vocabulary_settings
- get_vocabulary_categories / get_vocabulary_presets
- add_vocabulary_entry / remove_vocabulary_entry
- toggle_vocabulary_category / reset_vocabulary_category

Generated with [Claude Code](https://claude.ai/code)
via [Happy](https://happy.engineering)

Co-Authored-By: Claude <noreply@anthropic.com>
Co-Authored-By: Happy <yesreply@happy.engineering>
EOF
)"
```

---

## Task 7: Custom Vocabulary Frontend - Sidebar

Add Vocabulary section to sidebar navigation.

**Files:**
- Modify: `src/components/Sidebar.tsx`
- Modify: `src/App.tsx`

### Step 1: Update View type in Sidebar.tsx

Edit `src/components/Sidebar.tsx` line 3:

```typescript
type View = "main" | "settings" | "history" | "vocabulary" | "onboarding";
```

### Step 2: Add vocabulary to NAV_ITEMS

Add after the history item in NAV_ITEMS:

```typescript
{
  id: "vocabulary",
  label: "Vocabulary",
  iconPath: "M12 6.253v13m0-13C10.832 5.477 9.246 5 7.5 5S4.168 5.477 3 6.253v13C4.168 18.477 5.754 18 7.5 18s3.332.477 4.5 1.253m0-13C13.168 5.477 14.754 5 16.5 5c1.747 0 3.332.477 4.5 1.253v13C19.832 18.477 18.247 18 16.5 18c-1.746 0-3.332.477-4.5 1.253",
},
```

### Step 3: Update View type in App.tsx

Edit `src/App.tsx` line 11:

```typescript
type View = "main" | "settings" | "history" | "vocabulary" | "onboarding";
```

### Step 4: Add vocabulary view placeholder

In App.tsx, update the main content area to handle vocabulary view. Find the section with Settings and History views and add:

```tsx
) : view === "vocabulary" ? (
  <div className="max-w-4xl mx-auto">
    <h1 className="text-2xl font-bold text-gray-900 mb-6">Vocabulary</h1>
    <p className="text-gray-500">Coming soon...</p>
  </div>
```

### Step 5: Run and verify

Run: `npm run tauri dev`

Expected: Vocabulary appears in sidebar between History and Settings. Clicking it shows placeholder.

### Step 6: Commit

```bash
git add src/components/Sidebar.tsx src/App.tsx
git commit -m "$(cat <<'EOF'
feat(sidebar): add Vocabulary navigation item

- Add vocabulary to View type
- Add Vocabulary nav item with book icon
- Placeholder view for vocabulary page

Generated with [Claude Code](https://claude.ai/code)
via [Happy](https://happy.engineering)

Co-Authored-By: Claude <noreply@anthropic.com>
Co-Authored-By: Happy <yesreply@happy.engineering>
EOF
)"
```

---

## Task 8: Custom Vocabulary Frontend - Component

Create the full Vocabulary component.

**Files:**
- Create: `src/components/Vocabulary.tsx`
- Modify: `src/App.tsx`

### Step 1: Create Vocabulary.tsx

Create `src/components/Vocabulary.tsx`:

```tsx
import { useState, useEffect, useCallback } from "react";
import { invoke } from "@tauri-apps/api/core";

interface VocabularyEntry {
  term: string;
  replacement: string | null;
  category: string;
  is_user_modified: boolean;
}

interface VocabularySettings {
  entries: VocabularyEntry[];
  enabled_categories: string[];
}

const CATEGORY_LABELS: Record<string, string> = {
  people: "People",
  technical: "Technical",
  medical: "Medical",
  legal: "Legal",
  business: "Business",
  custom: "Custom",
};

export default function Vocabulary() {
  const [settings, setSettings] = useState<VocabularySettings>({
    entries: [],
    enabled_categories: [],
  });
  const [categories, setCategories] = useState<string[]>([]);
  const [isLoading, setIsLoading] = useState(true);
  const [showAddModal, setShowAddModal] = useState(false);
  const [newTerm, setNewTerm] = useState("");
  const [newReplacement, setNewReplacement] = useState("");
  const [newCategory, setNewCategory] = useState("custom");
  const [expandedCategories, setExpandedCategories] = useState<Set<string>>(new Set(["people", "custom"]));

  useEffect(() => {
    loadVocabulary();
  }, []);

  async function loadVocabulary() {
    try {
      setIsLoading(true);
      const [vocabSettings, cats] = await Promise.all([
        invoke<VocabularySettings>("get_vocabulary_settings"),
        invoke<string[]>("get_vocabulary_categories"),
      ]);
      setSettings(vocabSettings);
      setCategories(cats);
    } catch (e) {
      console.error("Failed to load vocabulary:", e);
    } finally {
      setIsLoading(false);
    }
  }

  const toggleCategory = useCallback(async (category: string) => {
    const isEnabled = settings.enabled_categories.includes(category);
    try {
      await invoke("toggle_vocabulary_category", { category, enabled: !isEnabled });
      setSettings(prev => ({
        ...prev,
        enabled_categories: isEnabled
          ? prev.enabled_categories.filter(c => c !== category)
          : [...prev.enabled_categories, category],
      }));
    } catch (e) {
      console.error("Failed to toggle category:", e);
    }
  }, [settings.enabled_categories]);

  const addEntry = useCallback(async () => {
    if (!newTerm.trim()) return;

    const entry: VocabularyEntry = {
      term: newTerm.trim(),
      replacement: newReplacement.trim() || null,
      category: newCategory,
      is_user_modified: true,
    };

    try {
      await invoke("add_vocabulary_entry", { entry });
      setSettings(prev => ({
        ...prev,
        entries: [...prev.entries, entry],
      }));
      setNewTerm("");
      setNewReplacement("");
      setShowAddModal(false);
    } catch (e) {
      console.error("Failed to add entry:", e);
    }
  }, [newTerm, newReplacement, newCategory]);

  const removeEntry = useCallback(async (term: string, category: string) => {
    try {
      await invoke("remove_vocabulary_entry", { term, category });
      setSettings(prev => ({
        ...prev,
        entries: prev.entries.filter(e => !(e.term === term && e.category === category)),
      }));
    } catch (e) {
      console.error("Failed to remove entry:", e);
    }
  }, []);

  const resetCategory = useCallback(async (category: string) => {
    try {
      await invoke("reset_vocabulary_category", { category });
      await loadVocabulary(); // Reload to get fresh presets
    } catch (e) {
      console.error("Failed to reset category:", e);
    }
  }, []);

  const toggleExpanded = useCallback((category: string) => {
    setExpandedCategories(prev => {
      const next = new Set(prev);
      if (next.has(category)) {
        next.delete(category);
      } else {
        next.add(category);
      }
      return next;
    });
  }, []);

  const getEntriesForCategory = (category: string) => {
    return settings.entries.filter(e => e.category === category);
  };

  if (isLoading) {
    return (
      <div className="max-w-4xl mx-auto p-6">
        <div className="animate-pulse">
          <div className="h-8 bg-gray-200 rounded w-48 mb-6"></div>
          <div className="h-12 bg-gray-200 rounded mb-4"></div>
          <div className="h-32 bg-gray-200 rounded"></div>
        </div>
      </div>
    );
  }

  return (
    <div className="max-w-4xl mx-auto">
      {/* Header */}
      <div className="flex items-center justify-between mb-6">
        <div>
          <h1 className="text-2xl font-bold text-gray-900">Vocabulary</h1>
          <p className="text-gray-500 mt-1">Add custom terms to improve transcription accuracy</p>
        </div>
        <button
          onClick={() => setShowAddModal(true)}
          className="px-4 py-2 bg-orange-500 text-white rounded-lg hover:bg-orange-600 transition-colors flex items-center gap-2"
        >
          <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 4v16m8-8H4" />
          </svg>
          Add Term
        </button>
      </div>

      {/* Category Chips */}
      <div className="flex flex-wrap gap-2 mb-6">
        {categories.map(category => {
          const isEnabled = settings.enabled_categories.includes(category);
          const count = getEntriesForCategory(category).length;
          return (
            <button
              key={category}
              onClick={() => toggleCategory(category)}
              className={`px-3 py-1.5 rounded-full text-sm font-medium transition-colors ${
                isEnabled
                  ? "bg-orange-100 text-orange-700 hover:bg-orange-200"
                  : "bg-gray-100 text-gray-500 hover:bg-gray-200"
              }`}
            >
              {CATEGORY_LABELS[category] || category}
              {count > 0 && (
                <span className={`ml-1.5 ${isEnabled ? "text-orange-500" : "text-gray-400"}`}>
                  ({count})
                </span>
              )}
            </button>
          );
        })}
      </div>

      {/* Category Sections */}
      <div className="space-y-4">
        {categories.map(category => {
          const entries = getEntriesForCategory(category);
          const isExpanded = expandedCategories.has(category);
          const isEnabled = settings.enabled_categories.includes(category);
          const hasUserModified = entries.some(e => e.is_user_modified);

          return (
            <div
              key={category}
              className={`bg-white rounded-xl border ${
                isEnabled ? "border-orange-200" : "border-gray-200"
              }`}
            >
              {/* Category Header */}
              <button
                onClick={() => toggleExpanded(category)}
                className="w-full px-4 py-3 flex items-center justify-between hover:bg-gray-50 rounded-t-xl"
              >
                <div className="flex items-center gap-3">
                  <span className={`font-medium ${isEnabled ? "text-gray-900" : "text-gray-500"}`}>
                    {CATEGORY_LABELS[category] || category}
                  </span>
                  <span className="text-sm text-gray-400">
                    {entries.length} {entries.length === 1 ? "term" : "terms"}
                  </span>
                </div>
                <div className="flex items-center gap-2">
                  {hasUserModified && (
                    <button
                      onClick={(e) => {
                        e.stopPropagation();
                        resetCategory(category);
                      }}
                      className="text-xs text-gray-400 hover:text-gray-600 px-2 py-1 hover:bg-gray-100 rounded"
                    >
                      Reset
                    </button>
                  )}
                  <svg
                    className={`w-5 h-5 text-gray-400 transition-transform ${
                      isExpanded ? "rotate-180" : ""
                    }`}
                    fill="none"
                    stroke="currentColor"
                    viewBox="0 0 24 24"
                  >
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M19 9l-7 7-7-7" />
                  </svg>
                </div>
              </button>

              {/* Entries List */}
              {isExpanded && (
                <div className="border-t border-gray-100">
                  {entries.length === 0 ? (
                    <div className="px-4 py-6 text-center text-gray-400">
                      No terms yet. Click "Add Term" to get started.
                    </div>
                  ) : (
                    <ul className="divide-y divide-gray-50">
                      {entries.map((entry, idx) => (
                        <li
                          key={`${entry.term}-${idx}`}
                          className="px-4 py-3 flex items-center justify-between hover:bg-gray-50"
                        >
                          <div className="flex items-center gap-4">
                            <span className="font-medium text-gray-900">{entry.term}</span>
                            {entry.replacement && (
                              <>
                                <span className="text-gray-400">→</span>
                                <span className="text-gray-600">{entry.replacement}</span>
                              </>
                            )}
                            {entry.is_user_modified && (
                              <span className="text-xs text-orange-500">(custom)</span>
                            )}
                          </div>
                          <button
                            onClick={() => removeEntry(entry.term, entry.category)}
                            className="p-1 text-gray-400 hover:text-red-500 hover:bg-red-50 rounded"
                          >
                            <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M6 18L18 6M6 6l12 12" />
                            </svg>
                          </button>
                        </li>
                      ))}
                    </ul>
                  )}
                </div>
              )}
            </div>
          );
        })}
      </div>

      {/* Add Term Modal */}
      {showAddModal && (
        <div className="fixed inset-0 bg-black/50 flex items-center justify-center z-50">
          <div className="bg-white rounded-2xl p-6 w-full max-w-md shadow-xl">
            <h2 className="text-xl font-semibold text-gray-900 mb-4">Add Term</h2>

            <div className="space-y-4">
              <div>
                <label className="block text-sm font-medium text-gray-700 mb-1">
                  Word or Phrase
                </label>
                <input
                  type="text"
                  value={newTerm}
                  onChange={(e) => setNewTerm(e.target.value)}
                  placeholder="e.g., Dr. Chen"
                  className="w-full px-3 py-2 border border-gray-200 rounded-lg focus:outline-none focus:ring-2 focus:ring-orange-500"
                  autoFocus
                />
              </div>

              <div>
                <label className="block text-sm font-medium text-gray-700 mb-1">
                  Replace with <span className="text-gray-400">(optional)</span>
                </label>
                <input
                  type="text"
                  value={newReplacement}
                  onChange={(e) => setNewReplacement(e.target.value)}
                  placeholder="e.g., Dr. Chen"
                  className="w-full px-3 py-2 border border-gray-200 rounded-lg focus:outline-none focus:ring-2 focus:ring-orange-500"
                />
                <p className="mt-1 text-xs text-gray-400">
                  Auto-correct transcription to this text
                </p>
              </div>

              <div>
                <label className="block text-sm font-medium text-gray-700 mb-1">
                  Category
                </label>
                <select
                  value={newCategory}
                  onChange={(e) => setNewCategory(e.target.value)}
                  className="w-full px-3 py-2 border border-gray-200 rounded-lg focus:outline-none focus:ring-2 focus:ring-orange-500"
                >
                  {categories.map(cat => (
                    <option key={cat} value={cat}>
                      {CATEGORY_LABELS[cat] || cat}
                    </option>
                  ))}
                </select>
              </div>
            </div>

            <div className="flex justify-end gap-3 mt-6">
              <button
                onClick={() => {
                  setShowAddModal(false);
                  setNewTerm("");
                  setNewReplacement("");
                }}
                className="px-4 py-2 text-gray-600 hover:bg-gray-100 rounded-lg transition-colors"
              >
                Cancel
              </button>
              <button
                onClick={addEntry}
                disabled={!newTerm.trim()}
                className="px-4 py-2 bg-orange-500 text-white rounded-lg hover:bg-orange-600 transition-colors disabled:opacity-50 disabled:cursor-not-allowed"
              >
                Add
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
```

### Step 2: Import and use Vocabulary in App.tsx

Add import at top of App.tsx:

```typescript
import Vocabulary from "./components/Vocabulary";
```

Update the view rendering section:

```tsx
) : view === "vocabulary" ? (
  <Vocabulary />
```

### Step 3: Run and verify

Run: `npm run tauri dev`

Expected:
- Vocabulary page loads with categories
- Can toggle categories on/off
- Can add new terms with modal
- Can delete terms
- Can reset categories to presets

### Step 4: Commit

```bash
git add src/components/Vocabulary.tsx src/App.tsx
git commit -m "$(cat <<'EOF'
feat(vocabulary): add full vocabulary management UI

- Category chips with enable/disable toggle
- Expandable category sections
- Add term modal with category selection
- Delete terms with confirmation
- Reset category to presets
- Visual indicators for user-modified terms

Generated with [Claude Code](https://claude.ai/code)
via [Happy](https://happy.engineering)

Co-Authored-By: Claude <noreply@anthropic.com>
Co-Authored-By: Happy <yesreply@happy.engineering>
EOF
)"
```

---

## Task 9: Integration - Wire Up Vocabulary Replacements

Connect vocabulary replacements to the transcription pipeline.

**Files:**
- Modify: `src-tauri/src/lib.rs` (transcription flow)

### Step 1: Update transcription to use vocabulary

Find the transcription processing code in `lib.rs` where `post_process` is called. Update to use vocabulary replacements:

```rust
// Get vocabulary entries for replacement
let vocab_entries: Vec<_> = settings.vocabulary_settings.entries
    .iter()
    .filter(|e| settings.vocabulary_settings.enabled_categories.contains(&e.category))
    .cloned()
    .collect();

// Apply post-processing with vocabulary
let processed_text = text_cleanup::post_process_with_vocabulary(
    &text,
    settings.remove_filler_words,
    settings.remove_repetitions,
    settings.remove_filler_words, // self-corrections tied to filler removal
    &vocab_entries,
);
```

### Step 2: Verify imports

Ensure `text_cleanup` and `vocabulary` modules are imported where needed.

### Step 3: Build and test

Run: `cd src-tauri && cargo build`

Then test manually:
1. Add a vocabulary term (e.g., "mike" → "Mike")
2. Enable the category
3. Record speech containing the term
4. Verify auto-replacement works

### Step 4: Commit

```bash
git add src-tauri/src/lib.rs
git commit -m "$(cat <<'EOF'
feat(transcription): integrate vocabulary replacements

- Apply vocabulary replacements during post-processing
- Only use entries from enabled categories
- Maintains backwards compatibility

Generated with [Claude Code](https://claude.ai/code)
via [Happy](https://happy.engineering)

Co-Authored-By: Claude <noreply@anthropic.com>
Co-Authored-By: Happy <yesreply@happy.engineering>
EOF
)"
```

---

## Task 10: Polish and Final Testing

Final testing and polish.

**Files:**
- Various (bug fixes as discovered)

### Step 1: Test model labels

1. Open Settings
2. Verify model dropdown shows descriptive labels
3. Verify "Medium — Accurate • Recommended" is default

### Step 2: Test calibration prominence

1. Reset tutorial: `localStorage.removeItem('whiskey_tutorial_complete')`
2. Reload app
3. Verify welcome message mentions "something no other dictation app does"
4. Complete calibration
5. Verify completion message mentions recalibration in Settings
6. Go to Settings, verify recalibration button is visible

### Step 3: Test vocabulary

1. Navigate to Vocabulary
2. Add a term to People category (e.g., "sarah" → "Sarah")
3. Enable People category
4. Record speech mentioning "sarah"
5. Verify output shows "Sarah" (capitalized)
6. Disable People category
7. Record same speech
8. Verify no replacement happens

### Step 4: Test vocabulary presets

1. Enable Technical category
2. Verify preset terms appear (API, GitHub, etc.)
3. Add a custom term to Technical
4. Click Reset
5. Verify custom term removed, presets restored

### Step 5: Run all tests

Run: `cd src-tauri && cargo test`
Run: `npm test`

Expected: All tests pass

### Step 6: Final commit

```bash
git add -A
git commit -m "$(cat <<'EOF'
chore: v1.0 launch features complete

Features implemented:
- Model speed/accuracy labels with medium as default
- Calibration prominence in onboarding
- Full custom vocabulary UI with presets and auto-replacement

Ready for launch testing.

Generated with [Claude Code](https://claude.ai/code)
via [Happy](https://happy.engineering)

Co-Authored-By: Claude <noreply@anthropic.com>
Co-Authored-By: Happy <yesreply@happy.engineering>
EOF
)"
```

---

## Summary

| Task | Description | Estimated Time |
|------|-------------|----------------|
| 1 | Model Labels | 1-2 hours |
| 2 | Calibration Prominence | 1-2 hours |
| 3 | Vocabulary Data Structures | 1-2 hours |
| 4 | Auto-Replacement Logic | 2-3 hours |
| 5 | Settings Integration | 1-2 hours |
| 6 | Tauri Commands | 1-2 hours |
| 7 | Sidebar Navigation | 30 min |
| 8 | Vocabulary Component | 3-4 hours |
| 9 | Integration | 1 hour |
| 10 | Polish & Testing | 2-3 hours |
| **Total** | | **~15-22 hours** |
