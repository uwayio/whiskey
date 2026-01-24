use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::calibration::CalibrationResult;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Settings {
    pub openai_api_key: String,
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
}

fn default_language() -> String {
    "auto".to_string()
}

fn default_beam_size() -> u32 {
    8  // Increased from 5 based on benchmark: 11.8% vs 13.2% WER
}

fn default_noise_reduction_strength() -> f32 {
    0.7
}

fn default_entropy_threshold() -> f32 {
    3.2
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            openai_api_key: String::new(),
            anthropic_api_key: String::new(),
            ai_provider: "none".to_string(),
            hotkey: "CommandOrControl+Shift+Space".to_string(),
            recording_mode: "hold".to_string(),
            whisper_model: "small".to_string(),  // Better accuracy: ~5-7% WER vs ~8-10% for base
            auto_paste: true,
            language: "auto".to_string(),
            beam_size: 8,  // Increased from 5 based on benchmark
            coreml_enabled: false,
            whisper_model_path: None,
            coreml_model_path: None,
            calibration_result: None,
            noise_reduction_enabled: false,
            noise_reduction_strength: 0.7,
            entropy_threshold: 3.2,
        }
    }
}

impl Settings {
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
        }
        Ok(())
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::config_path()?;
        let content = serde_json::to_string_pretty(self)?;
        std::fs::write(path, content)?;
        Ok(())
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
        assert_eq!(settings.whisper_model, "small");
        assert!(settings.auto_paste);
        assert_eq!(settings.language, "auto");
        assert_eq!(settings.beam_size, 8);
        assert!(!settings.coreml_enabled);
        assert!(settings.whisper_model_path.is_none());
        assert!(settings.coreml_model_path.is_none());
    }

    #[test]
    fn test_serialize_settings() {
        let settings = Settings::default();
        let json = serde_json::to_string(&settings).unwrap();

        // Verify key fields are present
        assert!(json.contains("\"openai_api_key\""));
        assert!(json.contains("\"hotkey\""));
        assert!(json.contains("\"language\""));
        assert!(json.contains("\"auto_paste\""));
        assert!(json.contains("\"coreml_enabled\""));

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
        original.openai_api_key = "test-key".to_string();
        original.language = "en".to_string();
        original.hotkey = "Ctrl+Shift+R".to_string();
        original.set_whisper_model_path("/models/whisper.bin".to_string());

        let json = serde_json::to_string(&original).unwrap();
        let restored: Settings = serde_json::from_str(&json).unwrap();

        assert_eq!(original.openai_api_key, restored.openai_api_key);
        assert_eq!(original.language, restored.language);
        assert_eq!(original.hotkey, restored.hotkey);
        assert_eq!(original.whisper_model_path(), restored.whisper_model_path());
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
}
