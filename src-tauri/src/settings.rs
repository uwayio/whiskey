use anyhow::Result;
use log::{debug, warn};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::calibration::CalibrationResult;
use crate::keychain;
use crate::vocabulary::{VocabularyEntry, VocabularySettings};

/// Maximum beam size supported by Whisper (whisper_full_with_state max decoders)
pub const MAX_BEAM_SIZE: u32 = 8;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Settings {
    /// API keys are stored in Keychain on macOS, not in the JSON file
    /// These fields are kept in memory but not serialized to disk
    #[serde(skip_serializing, default)]
    pub openai_api_key: String,
    #[serde(skip_serializing, default)]
    pub anthropic_api_key: String,
    pub ai_provider: String,
    pub hotkey: String,
    pub recording_mode: String,
    pub whisper_model: String,
    pub auto_paste: bool,
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default = "default_beam_size")]
    pub beam_size: u32,
    #[serde(default)]
    pub coreml_enabled: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    whisper_model_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    coreml_model_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calibration_result: Option<CalibrationResult>,
    #[serde(default)]
    pub noise_reduction_enabled: bool,
    #[serde(default = "default_noise_reduction_strength")]
    pub noise_reduction_strength: f32,
    #[serde(default = "default_entropy_threshold")]
    pub entropy_threshold: f32,
    #[serde(default)]
    pub translate_to_english: bool,
    #[serde(default)]
    pub remove_filler_words: bool,
    #[serde(default)]
    pub remove_repetitions: bool,
    /// Custom vocabulary/terms to prime Whisper for better recognition
    /// Users can add domain-specific words, names, technical terms
    #[serde(default)]
    pub custom_vocabulary: Vec<String>,
    /// Segment filter threshold - segments with no_speech_probability above this are filtered out
    /// Higher values = more aggressive filtering (may remove quiet speech)
    /// Lower values = less filtering (may include noise/silence)
    /// Range: 0.5 - 1.0, Default: 0.8
    #[serde(default = "default_segment_filter_threshold")]
    pub segment_filter_threshold: f32,
    /// New vocabulary system with categories and auto-replacement
    #[serde(default)]
    pub vocabulary_settings: VocabularySettings,
    /// Pause media players (Apple Music, Spotify) during recording
    /// This prevents background audio from interfering with voice transcription
    #[serde(default)]
    pub pause_media_during_recording: bool,
    /// Selected input device ID (microphone)
    /// If None, the system default device will be used
    #[serde(default)]
    pub selected_input_device: Option<String>,
}

fn default_language() -> String {
    "auto".to_string()
}

fn default_beam_size() -> u32 {
    8  // Maximum supported by Whisper (whisper_full_with_state max decoders = 8)
}

fn default_noise_reduction_strength() -> f32 {
    0.7
}

fn default_entropy_threshold() -> f32 {
    3.2
}

fn default_segment_filter_threshold() -> f32 {
    0.8  // Filter segments with >80% probability of no speech
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            openai_api_key: String::new(),
            anthropic_api_key: String::new(),
            ai_provider: "none".to_string(),
            hotkey: "CommandOrControl+Shift+Space".to_string(),
            recording_mode: "hold".to_string(),
            whisper_model: "medium".to_string(),  // Recommended: good accuracy with reasonable speed
            auto_paste: true,
            language: "auto".to_string(),
            beam_size: 8,  // Maximum supported by Whisper
            coreml_enabled: false,
            whisper_model_path: None,
            coreml_model_path: None,
            calibration_result: None,
            noise_reduction_enabled: false,
            noise_reduction_strength: 0.7,
            entropy_threshold: 3.2,
            translate_to_english: false,
            remove_filler_words: false,
            remove_repetitions: false,
            custom_vocabulary: Vec::new(),
            segment_filter_threshold: 0.8,
            vocabulary_settings: VocabularySettings::default(),
            pause_media_during_recording: false,
            selected_input_device: None,
        }
    }
}

/// Default hotkey to use when validation fails or as fallback
pub const DEFAULT_HOTKEY: &str = "CommandOrControl+Shift+Space";
/// Fallback hotkey if default fails (less likely to conflict with system shortcuts)
pub const FALLBACK_HOTKEY: &str = "CommandOrControl+Shift+R";

/// Validates that a hotkey string is well-formed and safe to register.
///
/// Returns `true` if the hotkey:
/// - Has at least one valid key
/// - Has at least one modifier (unless it's a function key F1-F12)
/// - Is not just a single character key without modifiers
pub fn is_valid_hotkey(hotkey: &str) -> bool {
    let parts: Vec<&str> = hotkey.split('+').map(|s| s.trim()).filter(|s| !s.is_empty()).collect();
    if parts.is_empty() {
        return false;
    }

    let has_modifier = parts.iter().any(|p| {
        matches!(p.to_lowercase().as_str(),
            "commandorcontrol" | "cmdorctrl" | "command" | "cmd" | "super" |
            "control" | "ctrl" | "shift" | "alt" | "option" | "meta"
        )
    });

    // Check for function keys (F1-F12)
    let is_function_key_only = parts.iter().any(|p| {
        let p_lower = p.to_lowercase();
        if p_lower.starts_with('f') && p_lower.len() <= 3 {
            // Try to parse the number after 'f'
            p_lower[1..].parse::<u32>().map(|n| n >= 1 && n <= 12).unwrap_or(false)
        } else {
            false
        }
    });

    let has_key = parts.iter().any(|p| {
        let p_lower = p.to_lowercase();
        // Function keys
        if p_lower.starts_with('f') && p_lower.len() <= 3 {
            if let Ok(n) = p_lower[1..].parse::<u32>() {
                return n >= 1 && n <= 12;
            }
        }
        // Other valid keys
        matches!(p_lower.as_str(),
            "space" | "enter" | "return" | "tab" | "escape" | "esc" |
            "backspace" | "delete" |
            "a" | "b" | "c" | "d" | "e" | "f" | "g" | "h" | "i" | "j" | "k" | "l" | "m" |
            "n" | "o" | "p" | "q" | "r" | "s" | "t" | "u" | "v" | "w" | "x" | "y" | "z" |
            "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9"
        )
    });

    // Function keys alone are valid, other keys need at least one modifier
    has_key && (has_modifier || is_function_key_only)
}

impl Settings {
    /// Validate settings and fix any invalid values.
    /// This is called after loading settings from disk to handle:
    /// - Corrupted/invalid hotkeys from previous versions
    /// - Invalid field values that could cause runtime errors
    pub fn validate_and_fix(&mut self) -> bool {
        let mut was_fixed = false;

        // Validate hotkey - must have at least one modifier (unless function key)
        if !is_valid_hotkey(&self.hotkey) {
            warn!(
                "[settings] Invalid hotkey '{}', resetting to default '{}'",
                self.hotkey, DEFAULT_HOTKEY
            );
            self.hotkey = DEFAULT_HOTKEY.to_string();
            was_fixed = true;
        }

        was_fixed
    }

    /// Build an initial prompt for Whisper priming
    /// Includes terms from enabled vocabulary categories and legacy custom_vocabulary
    /// Returns a default prompt optimized for dictation accuracy
    pub fn build_initial_prompt(&self) -> Option<String> {
        // Default prompt optimized for dictation quality (from benchmark tests)
        // This helps Whisper produce cleaner, more accurate transcriptions
        const DEFAULT_PROMPT: &str = "This is a clear voice dictation transcription.";

        // Collect terms from enabled categories in new vocabulary system
        let vocab_terms: Vec<&str> = self.vocabulary_settings.entries
            .iter()
            .filter(|e| self.vocabulary_settings.enabled_categories.contains(&e.category))
            .map(|e| e.term.as_str())
            .collect();

        // Also include legacy custom_vocabulary for backwards compatibility
        let legacy_terms: Vec<&str> = self.custom_vocabulary.iter().map(|s| s.as_str()).collect();

        // Combine all terms
        let all_terms: Vec<&str> = vocab_terms.into_iter().chain(legacy_terms).collect();

        if all_terms.is_empty() {
            // Return default prompt even without vocabulary
            // Benchmarks show this improves accuracy
            return Some(DEFAULT_PROMPT.to_string());
        }

        // Build a prompt that includes both default priming and vocabulary terms
        // This primes Whisper's language model to expect these words
        let vocab_list = all_terms.join(", ");
        Some(format!(
            "{} This transcript may include these terms: {}.",
            DEFAULT_PROMPT,
            vocab_list
        ))
    }

    fn config_path() -> Result<PathBuf> {
        let config_dir = dirs::config_dir()
            .ok_or_else(|| anyhow::anyhow!("Could not find config directory"))?;
        let app_dir = config_dir.join("whiskey");
        std::fs::create_dir_all(&app_dir)?;
        Ok(app_dir.join("settings.json"))
    }

    pub fn load(&mut self) -> Result<()> {
        let path = Self::config_path()?;
        if path.exists() {
            let content = std::fs::read_to_string(&path)?;
            *self = serde_json::from_str(&content)?;
            // Validate and clamp beam_size to Whisper's maximum
            if self.beam_size > MAX_BEAM_SIZE {
                self.beam_size = MAX_BEAM_SIZE;
            }
        }

        // Validate and fix any invalid settings (e.g., corrupted hotkeys)
        let was_fixed = self.validate_and_fix();

        // Load API keys from Keychain (macOS) or fall back to settings file for migration
        self.load_api_keys_from_keychain();

        // Migrate old vocabulary format if needed
        self.migrate_vocabulary();

        // If settings were fixed, save them back to disk
        if was_fixed {
            debug!("[settings] Settings were fixed, saving to disk");
            if let Err(e) = self.save() {
                warn!("[settings] Failed to save fixed settings: {}", e);
            }
        }

        Ok(())
    }

    pub fn save(&self) -> Result<()> {
        // Save API keys to Keychain (they won't be serialized to JSON)
        self.save_api_keys_to_keychain();

        let path = Self::config_path()?;
        let content = serde_json::to_string_pretty(self)?;
        std::fs::write(path, content)?;
        Ok(())
    }

    /// Load API keys from macOS Keychain
    fn load_api_keys_from_keychain(&mut self) {
        if !keychain::is_available() {
            debug!("Keychain not available, API keys will not be persisted securely");
            return;
        }

        // Load OpenAI key
        match keychain::get_api_key("openai") {
            Ok(Some(key)) => {
                debug!("Loaded OpenAI API key from Keychain");
                self.openai_api_key = key;
            }
            Ok(None) => {
                debug!("No OpenAI API key in Keychain");
            }
            Err(e) => {
                warn!("Failed to load OpenAI API key from Keychain: {}", e);
            }
        }

        // Load Anthropic key
        match keychain::get_api_key("anthropic") {
            Ok(Some(key)) => {
                debug!("Loaded Anthropic API key from Keychain");
                self.anthropic_api_key = key;
            }
            Ok(None) => {
                debug!("No Anthropic API key in Keychain");
            }
            Err(e) => {
                warn!("Failed to load Anthropic API key from Keychain: {}", e);
            }
        }
    }

    /// Save API keys to macOS Keychain
    fn save_api_keys_to_keychain(&self) {
        if !keychain::is_available() {
            debug!("Keychain not available, API keys will not be persisted securely");
            return;
        }

        // Save or delete OpenAI key
        if self.openai_api_key.is_empty() {
            if let Err(e) = keychain::delete_api_key("openai") {
                warn!("Failed to delete OpenAI API key from Keychain: {}", e);
            }
        } else if let Err(e) = keychain::store_api_key("openai", &self.openai_api_key) {
            warn!("Failed to store OpenAI API key in Keychain: {}", e);
        } else {
            debug!("Stored OpenAI API key in Keychain");
        }

        // Save or delete Anthropic key
        if self.anthropic_api_key.is_empty() {
            if let Err(e) = keychain::delete_api_key("anthropic") {
                warn!("Failed to delete Anthropic API key from Keychain: {}", e);
            }
        } else if let Err(e) = keychain::store_api_key("anthropic", &self.anthropic_api_key) {
            warn!("Failed to store Anthropic API key in Keychain: {}", e);
        } else {
            debug!("Stored Anthropic API key in Keychain");
        }
    }

    pub fn whisper_model_path(&self) -> Option<String> {
        self.whisper_model_path.clone()
    }

    pub fn set_whisper_model_path(&mut self, path: String) {
        self.whisper_model_path = Some(path);
    }

    pub fn coreml_model_path(&self) -> Option<String> {
        self.coreml_model_path.clone()
    }

    pub fn set_coreml_model_path(&mut self, path: String) {
        self.coreml_model_path = Some(path);
    }

    /// Migrate old custom_vocabulary Vec<String> to new VocabularySettings
    pub fn migrate_vocabulary(&mut self) {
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_settings() {
        let settings = Settings::default();
        assert_eq!(settings.openai_api_key, "");
        assert_eq!(settings.anthropic_api_key, "");
        assert_eq!(settings.ai_provider, "none");
        assert_eq!(settings.hotkey, "CommandOrControl+Shift+Space");
        assert_eq!(settings.recording_mode, "hold");
        assert_eq!(settings.whisper_model, "medium");
        assert!(settings.auto_paste);
        assert_eq!(settings.language, "auto");
        assert_eq!(settings.beam_size, 8);
        assert!(!settings.coreml_enabled);
        assert!(settings.whisper_model_path.is_none());
        assert!(settings.coreml_model_path.is_none());
        assert!(!settings.pause_media_during_recording);
    }

    #[test]
    fn test_serialize_settings() {
        let settings = Settings::default();
        let json = serde_json::to_string(&settings).unwrap();

        // Verify key fields are present
        assert!(json.contains("\"hotkey\""));
        assert!(json.contains("\"language\""));
        assert!(json.contains("\"auto_paste\""));
        assert!(json.contains("\"coreml_enabled\""));

        // API keys should NOT be serialized (stored in Keychain instead)
        assert!(!json.contains("openai_api_key"));
        assert!(!json.contains("anthropic_api_key"));

        // whisper_model_path and coreml_model_path should be skipped when None
        assert!(!json.contains("whisper_model_path"));
        assert!(!json.contains("coreml_model_path"));
    }

    #[test]
    fn test_serialize_with_model_path() {
        let mut settings = Settings::default();
        settings.set_whisper_model_path("/path/to/model.bin".to_string());

        let json = serde_json::to_string(&settings).unwrap();
        assert!(json.contains("whisper_model_path"));
        assert!(json.contains("/path/to/model.bin"));
    }

    #[test]
    fn test_deserialize_settings() {
        let json = r#"{
            "openai_api_key": "sk-test",
            "anthropic_api_key": "sk-ant-test",
            "ai_provider": "openai",
            "hotkey": "F5",
            "recording_mode": "toggle",
            "whisper_model": "small",
            "auto_paste": false,
            "language": "zh",
            "beam_size": 3
        }"#;

        let settings: Settings = serde_json::from_str(json).unwrap();
        assert_eq!(settings.openai_api_key, "sk-test");
        assert_eq!(settings.anthropic_api_key, "sk-ant-test");
        assert_eq!(settings.ai_provider, "openai");
        assert_eq!(settings.hotkey, "F5");
        assert_eq!(settings.recording_mode, "toggle");
        assert_eq!(settings.whisper_model, "small");
        assert!(!settings.auto_paste);
        assert_eq!(settings.language, "zh");
        assert_eq!(settings.beam_size, 3);
    }

    #[test]
    fn test_deserialize_missing_fields_uses_defaults() {
        // Old settings format without language, beam_size, and coreml fields
        let json = r#"{
            "openai_api_key": "",
            "anthropic_api_key": "",
            "ai_provider": "none",
            "hotkey": "CommandOrControl+Shift+Space",
            "recording_mode": "hold",
            "whisper_model": "base",
            "auto_paste": true
        }"#;

        let settings: Settings = serde_json::from_str(json).unwrap();
        // Should use default values for missing fields
        assert_eq!(settings.language, "auto");
        assert_eq!(settings.beam_size, 8);
        assert!(!settings.coreml_enabled);
    }

    #[test]
    fn test_roundtrip_serialization() {
        let mut original = Settings::default();
        // Note: API keys are NOT serialized to JSON (stored in Keychain)
        original.language = "en".to_string();
        original.hotkey = "Ctrl+Shift+R".to_string();
        original.set_whisper_model_path("/models/whisper.bin".to_string());

        let json = serde_json::to_string(&original).unwrap();
        let restored: Settings = serde_json::from_str(&json).unwrap();

        // API keys won't roundtrip through JSON (they use Keychain)
        assert_eq!(restored.openai_api_key, ""); // defaults to empty
        assert_eq!(original.language, restored.language);
        assert_eq!(original.hotkey, restored.hotkey);
        assert_eq!(original.whisper_model_path(), restored.whisper_model_path());
    }

    #[test]
    fn test_api_keys_not_in_json() {
        // Verify that API keys are NEVER written to JSON (security requirement)
        let mut settings = Settings::default();
        settings.openai_api_key = "sk-secret-key-12345".to_string();
        settings.anthropic_api_key = "sk-ant-secret-key".to_string();

        let json = serde_json::to_string(&settings).unwrap();

        // API keys must not appear in serialized JSON
        assert!(!json.contains("sk-secret"));
        assert!(!json.contains("sk-ant"));
        assert!(!json.contains("openai_api_key"));
        assert!(!json.contains("anthropic_api_key"));
    }

    #[test]
    fn test_whisper_model_path_accessor() {
        let mut settings = Settings::default();
        assert!(settings.whisper_model_path().is_none());

        settings.set_whisper_model_path("/test/path".to_string());
        assert_eq!(settings.whisper_model_path(), Some("/test/path".to_string()));
    }

    #[test]
    fn test_coreml_model_path_accessor() {
        let mut settings = Settings::default();
        assert!(settings.coreml_model_path().is_none());

        settings.set_coreml_model_path("/test/coreml/path".to_string());
        assert_eq!(settings.coreml_model_path(), Some("/test/coreml/path".to_string()));
    }

    #[test]
    fn test_calibration_result_field() {
        let settings = Settings::default();
        assert!(settings.calibration_result.is_none());
        assert!(!settings.noise_reduction_enabled);
        assert_eq!(settings.noise_reduction_strength, 0.7);
        assert_eq!(settings.entropy_threshold, 3.2);
    }

    #[test]
    fn test_custom_vocabulary_default() {
        let settings = Settings::default();
        assert!(settings.custom_vocabulary.is_empty());
    }

    #[test]
    fn test_build_initial_prompt_default() {
        let settings = Settings::default();
        // Now always returns a default prompt even without vocabulary
        let prompt = settings.build_initial_prompt();
        assert!(prompt.is_some());
        let prompt = prompt.unwrap();
        assert!(prompt.contains("dictation"));
    }

    #[test]
    fn test_build_initial_prompt_with_vocab() {
        let mut settings = Settings::default();
        settings.custom_vocabulary = vec![
            "Kubernetes".to_string(),
            "PostgreSQL".to_string(),
            "OAuth".to_string(),
        ];

        let prompt = settings.build_initial_prompt();
        assert!(prompt.is_some());
        let prompt = prompt.unwrap();
        // Should contain default prompt AND vocabulary
        assert!(prompt.contains("dictation"));
        assert!(prompt.contains("Kubernetes"));
        assert!(prompt.contains("PostgreSQL"));
        assert!(prompt.contains("OAuth"));
    }

    #[test]
    fn test_custom_vocabulary_serialization() {
        let mut settings = Settings::default();
        settings.custom_vocabulary = vec!["API".to_string(), "JSON".to_string()];

        let json = serde_json::to_string(&settings).unwrap();
        assert!(json.contains("custom_vocabulary"));
        assert!(json.contains("API"));
        assert!(json.contains("JSON"));

        let restored: Settings = serde_json::from_str(&json).unwrap();
        assert_eq!(restored.custom_vocabulary, vec!["API".to_string(), "JSON".to_string()]);
    }

    #[test]
    fn test_deserialize_without_custom_vocabulary() {
        // Old settings format without custom_vocabulary field
        let json = r#"{
            "openai_api_key": "",
            "anthropic_api_key": "",
            "ai_provider": "none",
            "hotkey": "CommandOrControl+Shift+Space",
            "recording_mode": "hold",
            "whisper_model": "small",
            "auto_paste": true
        }"#;

        let settings: Settings = serde_json::from_str(json).unwrap();
        // Should use default empty vector for missing custom_vocabulary
        assert!(settings.custom_vocabulary.is_empty());
    }

    #[test]
    fn test_segment_filter_threshold_default() {
        let settings = Settings::default();
        assert!((settings.segment_filter_threshold - 0.8).abs() < 0.01);
    }

    #[test]
    fn test_segment_filter_threshold_serialization() {
        let mut settings = Settings::default();
        settings.segment_filter_threshold = 0.9;

        let json = serde_json::to_string(&settings).unwrap();
        assert!(json.contains("segment_filter_threshold"));
        assert!(json.contains("0.9"));

        let restored: Settings = serde_json::from_str(&json).unwrap();
        assert!((restored.segment_filter_threshold - 0.9).abs() < 0.01);
    }

    #[test]
    fn test_deserialize_without_segment_filter_threshold() {
        // Old settings format without segment_filter_threshold field
        let json = r#"{
            "openai_api_key": "",
            "anthropic_api_key": "",
            "ai_provider": "none",
            "hotkey": "CommandOrControl+Shift+Space",
            "recording_mode": "hold",
            "whisper_model": "small",
            "auto_paste": true
        }"#;

        let settings: Settings = serde_json::from_str(json).unwrap();
        // Should use default value of 0.8 for missing segment_filter_threshold
        assert!((settings.segment_filter_threshold - 0.8).abs() < 0.01);
    }

    // --- Vocabulary settings integration tests ---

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
        assert!(settings.vocabulary_settings.entries.iter().any(|e| e.term == "AnotherTerm"));
        assert!(settings.vocabulary_settings.enabled_categories.contains(&"custom".to_string()));
        // All migrated entries should be marked as user_modified
        assert!(settings.vocabulary_settings.entries.iter().all(|e| e.is_user_modified));
    }

    #[test]
    fn test_migrate_vocabulary_no_double_migrate() {
        let mut settings = Settings::default();
        settings.custom_vocabulary = vec!["OldTerm".to_string()];

        // First migration
        settings.migrate_vocabulary();
        assert_eq!(settings.vocabulary_settings.entries.len(), 1);

        // Add more to old vocabulary
        settings.custom_vocabulary.push("NewTerm".to_string());

        // Second migration should NOT add more (entries already exist)
        settings.migrate_vocabulary();
        assert_eq!(settings.vocabulary_settings.entries.len(), 1);
    }

    #[test]
    fn test_build_initial_prompt_with_vocabulary_settings() {
        use crate::vocabulary::VocabularyEntry;

        let mut settings = Settings::default();
        settings.vocabulary_settings.entries = vec![
            VocabularyEntry::new("TestTerm", "technical"),
            VocabularyEntry::new("DisabledTerm", "medical"),
        ];
        // Only enable technical category
        settings.vocabulary_settings.enabled_categories = vec!["technical".to_string()];

        let prompt = settings.build_initial_prompt().unwrap();
        assert!(prompt.contains("TestTerm"));
        assert!(!prompt.contains("DisabledTerm")); // Not in enabled category
    }

    #[test]
    fn test_build_initial_prompt_combines_old_and_new() {
        use crate::vocabulary::VocabularyEntry;

        let mut settings = Settings::default();
        // New vocabulary system
        settings.vocabulary_settings.entries = vec![
            VocabularyEntry::new("NewTerm", "technical"),
        ];
        settings.vocabulary_settings.enabled_categories = vec!["technical".to_string()];
        // Old legacy vocabulary
        settings.custom_vocabulary = vec!["LegacyTerm".to_string()];

        let prompt = settings.build_initial_prompt().unwrap();
        assert!(prompt.contains("NewTerm"));
        assert!(prompt.contains("LegacyTerm"));
    }

    #[test]
    fn test_vocabulary_settings_serialization() {
        use crate::vocabulary::VocabularyEntry;

        let mut settings = Settings::default();
        settings.vocabulary_settings.entries = vec![
            VocabularyEntry::new("API", "technical").with_replacement("API"),
        ];
        settings.vocabulary_settings.enabled_categories = vec!["technical".to_string()];

        let json = serde_json::to_string(&settings).unwrap();
        assert!(json.contains("vocabulary_settings"));
        assert!(json.contains("API"));

        let restored: Settings = serde_json::from_str(&json).unwrap();
        assert_eq!(restored.vocabulary_settings.entries.len(), 1);
        assert_eq!(restored.vocabulary_settings.entries[0].term, "API");
    }

    // --- pause_media_during_recording tests ---

    #[test]
    fn test_pause_media_during_recording_default() {
        let settings = Settings::default();
        // Feature is opt-in, disabled by default
        assert!(!settings.pause_media_during_recording);
    }

    #[test]
    fn test_pause_media_during_recording_serialization() {
        let mut settings = Settings::default();
        settings.pause_media_during_recording = true;

        let json = serde_json::to_string(&settings).unwrap();
        assert!(json.contains("pause_media_during_recording"));
        assert!(json.contains("true"));

        let restored: Settings = serde_json::from_str(&json).unwrap();
        assert!(restored.pause_media_during_recording);
    }

    #[test]
    fn test_deserialize_without_pause_media_during_recording() {
        // Old settings format without pause_media_during_recording field
        let json = r#"{
            "openai_api_key": "",
            "anthropic_api_key": "",
            "ai_provider": "none",
            "hotkey": "CommandOrControl+Shift+Space",
            "recording_mode": "hold",
            "whisper_model": "small",
            "auto_paste": true
        }"#;

        let settings: Settings = serde_json::from_str(json).unwrap();
        // Should use default value of false for missing pause_media_during_recording
        assert!(!settings.pause_media_during_recording);
    }

    // --- selected_input_device tests ---

    #[test]
    fn test_selected_input_device_default() {
        let settings = Settings::default();
        // Default is None (use system default)
        assert!(settings.selected_input_device.is_none());
    }

    #[test]
    fn test_selected_input_device_serialization() {
        let mut settings = Settings::default();
        settings.selected_input_device = Some("MacBook Pro Microphone".to_string());

        let json = serde_json::to_string(&settings).unwrap();
        assert!(json.contains("selected_input_device"));
        assert!(json.contains("MacBook Pro Microphone"));

        let restored: Settings = serde_json::from_str(&json).unwrap();
        assert_eq!(restored.selected_input_device, Some("MacBook Pro Microphone".to_string()));
    }

    #[test]
    fn test_deserialize_without_selected_input_device() {
        // Old settings format without selected_input_device field
        let json = r#"{
            "openai_api_key": "",
            "anthropic_api_key": "",
            "ai_provider": "none",
            "hotkey": "CommandOrControl+Shift+Space",
            "recording_mode": "hold",
            "whisper_model": "small",
            "auto_paste": true
        }"#;

        let settings: Settings = serde_json::from_str(json).unwrap();
        // Should use default value of None for missing selected_input_device
        assert!(settings.selected_input_device.is_none());
    }

    #[test]
    fn test_selected_input_device_none_serialization() {
        let settings = Settings::default();

        let json = serde_json::to_string(&settings).unwrap();
        // None value should serialize as null
        assert!(json.contains("\"selected_input_device\":null"));

        let restored: Settings = serde_json::from_str(&json).unwrap();
        assert!(restored.selected_input_device.is_none());
    }

    // --- Hotkey validation tests ---

    #[test]
    fn test_is_valid_hotkey_with_modifiers() {
        // Valid hotkeys with modifiers
        assert!(is_valid_hotkey("CommandOrControl+Shift+Space"));
        assert!(is_valid_hotkey("Ctrl+Shift+A"));
        assert!(is_valid_hotkey("Cmd+Alt+R"));
        assert!(is_valid_hotkey("Control+Space"));
        assert!(is_valid_hotkey("Shift+Enter"));
        assert!(is_valid_hotkey("Alt+1"));
        assert!(is_valid_hotkey("Option+Delete"));
        assert!(is_valid_hotkey("Meta+Tab"));
        assert!(is_valid_hotkey("Super+Escape"));
    }

    #[test]
    fn test_is_valid_hotkey_function_keys() {
        // Function keys are valid without modifiers
        assert!(is_valid_hotkey("F1"));
        assert!(is_valid_hotkey("F2"));
        assert!(is_valid_hotkey("F5"));
        assert!(is_valid_hotkey("F10"));
        assert!(is_valid_hotkey("F11"));
        assert!(is_valid_hotkey("F12"));

        // Function keys with modifiers are also valid
        assert!(is_valid_hotkey("Ctrl+F5"));
        assert!(is_valid_hotkey("Shift+F1"));
    }

    #[test]
    fn test_is_valid_hotkey_invalid_no_modifier() {
        // Keys without modifiers (not function keys) are invalid
        assert!(!is_valid_hotkey("Space"));
        assert!(!is_valid_hotkey("A"));
        assert!(!is_valid_hotkey("Enter"));
        assert!(!is_valid_hotkey("1"));
        assert!(!is_valid_hotkey("Escape"));
    }

    #[test]
    fn test_is_valid_hotkey_invalid_empty() {
        // Empty or invalid strings
        assert!(!is_valid_hotkey(""));
        assert!(!is_valid_hotkey("   "));
        assert!(!is_valid_hotkey("+"));
        assert!(!is_valid_hotkey("++"));
    }

    #[test]
    fn test_is_valid_hotkey_invalid_only_modifiers() {
        // Only modifiers, no key
        assert!(!is_valid_hotkey("Ctrl"));
        assert!(!is_valid_hotkey("Ctrl+Shift"));
        assert!(!is_valid_hotkey("Cmd+Alt+Shift"));
    }

    #[test]
    fn test_is_valid_hotkey_invalid_unknown_parts() {
        // Unknown parts with no valid key
        assert!(!is_valid_hotkey("InvalidKey"));
        assert!(!is_valid_hotkey("Ctrl+Unknown"));
    }

    #[test]
    fn test_is_valid_hotkey_case_insensitive() {
        // Case should not matter
        assert!(is_valid_hotkey("COMMANDORCONTROL+SHIFT+SPACE"));
        assert!(is_valid_hotkey("commandorcontrol+shift+space"));
        assert!(is_valid_hotkey("f5"));
        assert!(is_valid_hotkey("F5"));
    }

    #[test]
    fn test_is_valid_hotkey_with_whitespace() {
        // Whitespace around parts should be handled
        assert!(is_valid_hotkey("Ctrl + Shift + A"));
        assert!(is_valid_hotkey("  F5  "));
    }

    #[test]
    fn test_is_valid_hotkey_invalid_function_key_numbers() {
        // F13+ are not standard function keys in our validation
        // F0 is not a valid function key
        assert!(!is_valid_hotkey("F0"));
        assert!(!is_valid_hotkey("F13"));
        assert!(!is_valid_hotkey("F99"));
    }

    #[test]
    fn test_validate_and_fix_valid_hotkey() {
        let mut settings = Settings::default();
        settings.hotkey = "Ctrl+Shift+A".to_string();
        let was_fixed = settings.validate_and_fix();
        assert!(!was_fixed);
        assert_eq!(settings.hotkey, "Ctrl+Shift+A");
    }

    #[test]
    fn test_validate_and_fix_invalid_hotkey_space_only() {
        let mut settings = Settings::default();
        settings.hotkey = "Space".to_string();
        let was_fixed = settings.validate_and_fix();
        assert!(was_fixed);
        assert_eq!(settings.hotkey, DEFAULT_HOTKEY);
    }

    #[test]
    fn test_validate_and_fix_invalid_hotkey_empty() {
        let mut settings = Settings::default();
        settings.hotkey = "".to_string();
        let was_fixed = settings.validate_and_fix();
        assert!(was_fixed);
        assert_eq!(settings.hotkey, DEFAULT_HOTKEY);
    }

    #[test]
    fn test_validate_and_fix_function_key() {
        let mut settings = Settings::default();
        settings.hotkey = "F5".to_string();
        let was_fixed = settings.validate_and_fix();
        assert!(!was_fixed);
        assert_eq!(settings.hotkey, "F5");
    }

    #[test]
    fn test_default_and_fallback_hotkeys_are_valid() {
        // Ensure our default and fallback hotkeys pass validation
        assert!(is_valid_hotkey(DEFAULT_HOTKEY));
        assert!(is_valid_hotkey(FALLBACK_HOTKEY));
    }
}
