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
