use anyhow::Result;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

use crate::settings::{is_valid_hotkey, DEFAULT_HOTKEY, FALLBACK_HOTKEY};

// Store the current registered shortcut so we can unregister it when changing
static CURRENT_SHORTCUT: Mutex<Option<Shortcut>> = Mutex::new(None);
// Store the active hotkey string for reference
static ACTIVE_HOTKEY: Mutex<Option<String>> = Mutex::new(None);

/// Parse a hotkey string like "CommandOrControl+Shift+Space" into a Shortcut
pub fn parse_hotkey(hotkey: &str) -> Result<Shortcut> {
    let parts: Vec<&str> = hotkey.split('+').collect();
    if parts.is_empty() {
        return Err(anyhow::anyhow!("Empty hotkey string"));
    }

    let mut modifiers = Modifiers::empty();
    let mut key_code: Option<Code> = None;

    for part in parts {
        let part = part.trim();
        match part.to_lowercase().as_str() {
            "commandorcontrol" | "cmdorctrl" | "command" | "cmd" | "super" => {
                modifiers |= Modifiers::SUPER;
            }
            "control" | "ctrl" => {
                modifiers |= Modifiers::CONTROL;
            }
            "shift" => {
                modifiers |= Modifiers::SHIFT;
            }
            "alt" | "option" => {
                modifiers |= Modifiers::ALT;
            }
            "meta" => {
                modifiers |= Modifiers::META;
            }
            // Keys
            "space" => key_code = Some(Code::Space),
            "enter" | "return" => key_code = Some(Code::Enter),
            "tab" => key_code = Some(Code::Tab),
            "escape" | "esc" => key_code = Some(Code::Escape),
            "backspace" => key_code = Some(Code::Backspace),
            "delete" => key_code = Some(Code::Delete),
            // Letters
            "a" => key_code = Some(Code::KeyA),
            "b" => key_code = Some(Code::KeyB),
            "c" => key_code = Some(Code::KeyC),
            "d" => key_code = Some(Code::KeyD),
            "e" => key_code = Some(Code::KeyE),
            "f" => key_code = Some(Code::KeyF),
            "g" => key_code = Some(Code::KeyG),
            "h" => key_code = Some(Code::KeyH),
            "i" => key_code = Some(Code::KeyI),
            "j" => key_code = Some(Code::KeyJ),
            "k" => key_code = Some(Code::KeyK),
            "l" => key_code = Some(Code::KeyL),
            "m" => key_code = Some(Code::KeyM),
            "n" => key_code = Some(Code::KeyN),
            "o" => key_code = Some(Code::KeyO),
            "p" => key_code = Some(Code::KeyP),
            "q" => key_code = Some(Code::KeyQ),
            "r" => key_code = Some(Code::KeyR),
            "s" => key_code = Some(Code::KeyS),
            "t" => key_code = Some(Code::KeyT),
            "u" => key_code = Some(Code::KeyU),
            "v" => key_code = Some(Code::KeyV),
            "w" => key_code = Some(Code::KeyW),
            "x" => key_code = Some(Code::KeyX),
            "y" => key_code = Some(Code::KeyY),
            "z" => key_code = Some(Code::KeyZ),
            // Numbers
            "0" => key_code = Some(Code::Digit0),
            "1" => key_code = Some(Code::Digit1),
            "2" => key_code = Some(Code::Digit2),
            "3" => key_code = Some(Code::Digit3),
            "4" => key_code = Some(Code::Digit4),
            "5" => key_code = Some(Code::Digit5),
            "6" => key_code = Some(Code::Digit6),
            "7" => key_code = Some(Code::Digit7),
            "8" => key_code = Some(Code::Digit8),
            "9" => key_code = Some(Code::Digit9),
            // Function keys
            "f1" => key_code = Some(Code::F1),
            "f2" => key_code = Some(Code::F2),
            "f3" => key_code = Some(Code::F3),
            "f4" => key_code = Some(Code::F4),
            "f5" => key_code = Some(Code::F5),
            "f6" => key_code = Some(Code::F6),
            "f7" => key_code = Some(Code::F7),
            "f8" => key_code = Some(Code::F8),
            "f9" => key_code = Some(Code::F9),
            "f10" => key_code = Some(Code::F10),
            "f11" => key_code = Some(Code::F11),
            "f12" => key_code = Some(Code::F12),
            _ => {
                // Unknown part - might be a key we haven't mapped
                eprintln!("Warning: Unknown hotkey part: {}", part);
            }
        }
    }

    let code = key_code.ok_or_else(|| anyhow::anyhow!("No valid key found in hotkey string"))?;

    Ok(Shortcut::new(
        if modifiers.is_empty() { None } else { Some(modifiers) },
        code,
    ))
}

/// Set up global shortcut with the given hotkey string
pub fn setup_global_shortcut(app: AppHandle) -> Result<()> {
    // Get hotkey from settings
    let hotkey_str = {
        let state: tauri::State<crate::AppState> = app.state();
        // Use blocking lock for sync context
        let settings = futures::executor::block_on(state.settings.lock());
        settings.hotkey.clone()
    };

    setup_global_shortcut_with_hotkey(app, &hotkey_str)
}

/// Result of hotkey registration attempt
#[derive(Debug, Clone)]
pub struct HotkeyRegistrationResult {
    /// Whether registration succeeded
    pub success: bool,
    /// The hotkey that was successfully registered (may differ from requested)
    pub registered_hotkey: Option<String>,
    /// Warning message if registration failed or used fallback
    pub warning: Option<String>,
}

/// Set up global shortcut with a specific hotkey string
/// If the primary hotkey fails, attempts fallback hotkeys
pub fn setup_global_shortcut_with_hotkey(app: AppHandle, hotkey_str: &str) -> Result<()> {
    // Validate hotkey format first
    if !is_valid_hotkey(hotkey_str) {
        eprintln!("Warning: Invalid hotkey format '{}' - hotkeys must include at least one modifier key (Cmd, Ctrl, Shift, Alt) unless using function keys (F1-F12)", hotkey_str);
        // Try with default hotkey instead
        return setup_global_shortcut_with_hotkey_internal(app, DEFAULT_HOTKEY, true);
    }

    setup_global_shortcut_with_hotkey_internal(app, hotkey_str, false)
}

/// Internal function that handles hotkey registration with fallback logic
fn setup_global_shortcut_with_hotkey_internal(app: AppHandle, hotkey_str: &str, is_fallback: bool) -> Result<()> {
    let shortcut = parse_hotkey(hotkey_str)?;

    // Unregister previous shortcut if any
    {
        let mut current = CURRENT_SHORTCUT.lock().map_err(|e| anyhow::anyhow!("{}", e))?;
        if let Some(old_shortcut) = current.take() {
            let _ = app.global_shortcut().unregister(old_shortcut);
        }
    }

    let app_clone = app.clone();

    // Set up the callback first
    if let Err(e) = app.global_shortcut().on_shortcut(shortcut, move |_app, _shortcut, event| {
        match event.state() {
            ShortcutState::Pressed => {
                println!("[DEBUG] Hotkey PRESSED - starting recording");
                let _ = _app.emit("hotkey-pressed", true);
                // Start recording
                let app_handle = _app.clone();
                std::thread::spawn(move || {
                    if let Err(e) = start_recording_sync(&app_handle) {
                        eprintln!("Failed to start recording: {}", e);
                    }
                });
            }
            ShortcutState::Released => {
                println!("[DEBUG] Hotkey RELEASED - stopping recording");
                let _ = _app.emit("hotkey-pressed", false);
                // Stop recording
                let app_handle = _app.clone();
                std::thread::spawn(move || {
                    if let Err(e) = stop_recording_sync(&app_handle) {
                        eprintln!("Failed to stop recording: {}", e);
                    }
                });
            }
        }
    }) {
        // Callback setup failed - try fallback if this wasn't already a fallback attempt
        let error_msg = format!("{}", e);
        eprintln!("Warning: Failed to set up global shortcut callback for '{}': {}", hotkey_str, error_msg);

        if !is_fallback && hotkey_str != FALLBACK_HOTKEY {
            eprintln!("Attempting fallback hotkey '{}'...", FALLBACK_HOTKEY);
            return setup_global_shortcut_with_hotkey_internal(app, FALLBACK_HOTKEY, true);
        }

        // Emit warning event to frontend
        let _ = app.emit("hotkey-warning", serde_json::json!({
            "error": error_msg,
            "message": "Failed to register hotkey. Grant accessibility permissions in System Preferences > Privacy & Security > Accessibility."
        }));

        eprintln!("The app will work but global hotkey won't be available.");
        eprintln!("You may need to grant accessibility permissions in System Preferences.");
        return Ok(()); // Don't fail, just warn
    }

    // Try to register the shortcut
    if let Err(e) = app_clone.global_shortcut().register(shortcut) {
        let error_msg = format!("{}", e);
        eprintln!("Warning: Failed to register global shortcut '{}': {}", hotkey_str, error_msg);

        // Determine error type and provide specific guidance
        let user_message = if error_msg.contains("RegisterEventHotKey failed") {
            format!(
                "Could not register hotkey '{}'. This may be because:\n\
                 1. The hotkey conflicts with a system shortcut (Spotlight, input switching, etc.)\n\
                 2. Another application has claimed this hotkey\n\
                 3. Accessibility permissions are not granted",
                hotkey_str
            )
        } else {
            format!("Failed to register hotkey '{}': {}", hotkey_str, error_msg)
        };

        // Try fallback if this wasn't already a fallback attempt
        if !is_fallback && hotkey_str != FALLBACK_HOTKEY {
            eprintln!("Attempting fallback hotkey '{}'...", FALLBACK_HOTKEY);
            return setup_global_shortcut_with_hotkey_internal(app_clone, FALLBACK_HOTKEY, true);
        }

        // Emit warning event to frontend
        let _ = app_clone.emit("hotkey-warning", serde_json::json!({
            "error": error_msg,
            "requestedHotkey": hotkey_str,
            "message": user_message
        }));

        eprintln!("The app will work but global hotkey won't be available.");
        eprintln!("Grant accessibility permissions: System Preferences > Privacy & Security > Accessibility");
    } else {
        // Store the registered shortcut and active hotkey
        if let Ok(mut current) = CURRENT_SHORTCUT.lock() {
            *current = Some(shortcut);
        }
        if let Ok(mut active) = ACTIVE_HOTKEY.lock() {
            *active = Some(hotkey_str.to_string());
        }

        // If we used a fallback, notify the user
        if is_fallback {
            println!("[DEBUG] Global shortcut registered with fallback: {}", hotkey_str);
            let _ = app_clone.emit("hotkey-fallback", serde_json::json!({
                "registeredHotkey": hotkey_str,
                "message": format!("Original hotkey could not be registered. Using '{}' instead.", hotkey_str)
            }));
        } else {
            println!("[DEBUG] Global shortcut registered: {}", hotkey_str);
        }
    }

    Ok(())
}

/// Get the currently active hotkey string
pub fn get_active_hotkey() -> Option<String> {
    ACTIVE_HOTKEY.lock().ok().and_then(|guard| guard.clone())
}

/// Update the global shortcut to a new hotkey
pub fn update_global_shortcut(app: &AppHandle, new_hotkey: &str) -> Result<()> {
    setup_global_shortcut_with_hotkey(app.clone(), new_hotkey)
}

/// Check if accessibility permissions are granted (macOS)
#[cfg(target_os = "macos")]
pub fn check_accessibility_permission() -> bool {
    use std::process::Command;

    // Use AppleScript to check if we can control System Events
    let output = Command::new("osascript")
        .args(["-e", r#"tell application "System Events" to return true"#])
        .output();

    match output {
        Ok(o) => o.status.success(),
        Err(_) => false,
    }
}

#[cfg(not(target_os = "macos"))]
pub fn check_accessibility_permission() -> bool {
    true // Assume granted on other platforms
}

/// Request accessibility permissions (macOS) - opens System Preferences
#[cfg(target_os = "macos")]
pub fn request_accessibility_permission() -> Result<()> {
    use std::process::Command;

    // Open System Preferences to Accessibility pane
    Command::new("open")
        .args(["x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility"])
        .spawn()?;

    Ok(())
}

#[cfg(not(target_os = "macos"))]
pub fn request_accessibility_permission() -> Result<()> {
    Ok(())
}

fn start_recording_sync(app: &AppHandle) -> Result<()> {
    use crate::AppState;
    use crate::audio::AudioRecorder;
    use crate::indicator_window;
    use crate::output;

    let state: tauri::State<AppState> = app.state();

    {
        let is_recording = state.is_recording.lock().map_err(|e| anyhow::anyhow!("{}", e))?;
        if *is_recording {
            return Ok(());
        }
    }

    // Check for selected text BEFORE recording starts (for prompt mode)
    let selected = match output::get_selected_text() {
        Ok(text) => {
            if let Some(ref t) = text {
                println!("[DEBUG] hotkey start_recording: captured selected text ({} chars)", t.len());
            }
            text
        }
        Err(e) => {
            eprintln!("Failed to get selected text: {}", e);
            None
        }
    };

    // Store selected text in state
    {
        let mut selected_text = state.selected_text.lock().map_err(|e| anyhow::anyhow!("{}", e))?;
        *selected_text = selected.clone();
    }

    let mut recorder = AudioRecorder::new()?;
    recorder.start()?;

    {
        let mut audio_recorder = state.audio_recorder.lock().map_err(|e| anyhow::anyhow!("{}", e))?;
        *audio_recorder = Some(recorder);
        let mut is_recording = state.is_recording.lock().map_err(|e| anyhow::anyhow!("{}", e))?;
        *is_recording = true;
    }

    // Emit recording state with mode info
    let mode = if selected.is_some() { "prompt" } else { "transcribe" };
    let _ = app.emit("recording-state", serde_json::json!({ "recording": true, "mode": mode }));

    // Show floating indicator
    let indicator_message = if selected.is_some() {
        "Listening for instruction..."
    } else {
        "Listening"
    };
    if let Err(e) = indicator_window::show_indicator(app, "listening", Some(indicator_message)) {
        eprintln!("[DEBUG] hotkey start_recording: failed to show indicator: {}", e);
    }

    Ok(())
}

fn stop_recording_sync(app: &AppHandle) -> Result<()> {
    use crate::AppState;
    use crate::indicator_window;

    let state: tauri::State<AppState> = app.state();

    let (audio_data, selected_text) = {
        let mut is_recording = state.is_recording.lock().map_err(|e| anyhow::anyhow!("{}", e))?;
        if !*is_recording {
            return Ok(());
        }

        let mut audio_recorder = state.audio_recorder.lock().map_err(|e| anyhow::anyhow!("{}", e))?;
        let recorder = audio_recorder.take().ok_or_else(|| anyhow::anyhow!("No recorder"))?;
        *is_recording = false;

        // Get and clear selected text
        let mut selected = state.selected_text.lock().map_err(|e| anyhow::anyhow!("{}", e))?;
        let selected_text = selected.take();

        (recorder.stop()?, selected_text)
    };

    let _ = app.emit("recording-state", serde_json::json!({ "recording": false, "mode": "transcribe" }));

    // Update indicator to "thinking" state
    if let Err(e) = indicator_window::set_indicator_state(app, "thinking", Some("Thinking")) {
        eprintln!("[DEBUG] hotkey stop_recording: failed to update indicator: {}", e);
    }

    // Process transcription
    let app_clone = app.clone();
    let settings_arc = state.settings.clone();
    let whisper_ctx = state.whisper_context.clone();

    tauri::async_runtime::spawn(async move {
        let settings = settings_arc.lock().await.clone();
        match crate::process_transcription(whisper_ctx, settings, audio_data, selected_text).await {
            Ok(result) => {
                let _ = app_clone.emit("transcription-complete", result);
                // Show "done" indicator and auto-hide after 1.5 seconds
                indicator_window::show_done_and_hide(app_clone, Some("Done".to_string()), 1500);
            }
            Err(e) => {
                let _ = app_clone.emit("transcription-error", e.clone());
                // Show "error" indicator and auto-hide after 3 seconds
                indicator_window::show_error_and_hide(app_clone, Some(e), 3000);
            }
        }
    });

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    // Helper to check if modifiers contain expected flags
    // Note: Shortcut::new takes Option<Modifiers> but stores Modifiers directly
    // If None is passed, it becomes Modifiers::empty()
    fn has_modifier(shortcut: &Shortcut, modifier: Modifiers) -> bool {
        shortcut.mods.contains(modifier)
    }

    fn has_no_modifiers(shortcut: &Shortcut) -> bool {
        shortcut.mods.is_empty()
    }

    #[test]
    fn test_parse_hotkey_cmd_shift_space() {
        let shortcut = parse_hotkey("CommandOrControl+Shift+Space").unwrap();
        assert_eq!(shortcut.key, Code::Space);
        assert!(has_modifier(&shortcut, Modifiers::SUPER));
        assert!(has_modifier(&shortcut, Modifiers::SHIFT));
    }

    #[test]
    fn test_parse_hotkey_cmd_shift_r() {
        let shortcut = parse_hotkey("CommandOrControl+Shift+R").unwrap();
        assert_eq!(shortcut.key, Code::KeyR);
        assert!(has_modifier(&shortcut, Modifiers::SUPER));
        assert!(has_modifier(&shortcut, Modifiers::SHIFT));
    }

    #[test]
    fn test_parse_hotkey_function_key() {
        let shortcut = parse_hotkey("F5").unwrap();
        assert_eq!(shortcut.key, Code::F5);
        assert!(has_no_modifiers(&shortcut));
    }

    #[test]
    fn test_parse_hotkey_alt_space() {
        let shortcut = parse_hotkey("CommandOrControl+Alt+Space").unwrap();
        assert_eq!(shortcut.key, Code::Space);
        assert!(has_modifier(&shortcut, Modifiers::SUPER));
        assert!(has_modifier(&shortcut, Modifiers::ALT));
    }

    #[test]
    fn test_parse_hotkey_ctrl_only() {
        let shortcut = parse_hotkey("Control+A").unwrap();
        assert_eq!(shortcut.key, Code::KeyA);
        assert!(has_modifier(&shortcut, Modifiers::CONTROL));
    }

    #[test]
    fn test_parse_hotkey_all_letters() {
        for (letter, code) in [
            ("a", Code::KeyA), ("b", Code::KeyB), ("c", Code::KeyC),
            ("d", Code::KeyD), ("e", Code::KeyE), ("f", Code::KeyF),
            ("g", Code::KeyG), ("h", Code::KeyH), ("i", Code::KeyI),
            ("j", Code::KeyJ), ("k", Code::KeyK), ("l", Code::KeyL),
            ("m", Code::KeyM), ("n", Code::KeyN), ("o", Code::KeyO),
            ("p", Code::KeyP), ("q", Code::KeyQ), ("r", Code::KeyR),
            ("s", Code::KeyS), ("t", Code::KeyT), ("u", Code::KeyU),
            ("v", Code::KeyV), ("w", Code::KeyW), ("x", Code::KeyX),
            ("y", Code::KeyY), ("z", Code::KeyZ),
        ] {
            let shortcut = parse_hotkey(&format!("Ctrl+{}", letter)).unwrap();
            assert_eq!(shortcut.key, code, "Failed for letter {}", letter);
        }
    }

    #[test]
    fn test_parse_hotkey_digits() {
        for (digit, code) in [
            ("0", Code::Digit0), ("1", Code::Digit1), ("2", Code::Digit2),
            ("3", Code::Digit3), ("4", Code::Digit4), ("5", Code::Digit5),
            ("6", Code::Digit6), ("7", Code::Digit7), ("8", Code::Digit8),
            ("9", Code::Digit9),
        ] {
            let shortcut = parse_hotkey(&format!("Ctrl+{}", digit)).unwrap();
            assert_eq!(shortcut.key, code, "Failed for digit {}", digit);
        }
    }

    #[test]
    fn test_parse_hotkey_function_keys() {
        for (fkey, code) in [
            ("F1", Code::F1), ("F2", Code::F2), ("F3", Code::F3),
            ("F4", Code::F4), ("F5", Code::F5), ("F6", Code::F6),
            ("F7", Code::F7), ("F8", Code::F8), ("F9", Code::F9),
            ("F10", Code::F10), ("F11", Code::F11), ("F12", Code::F12),
        ] {
            let shortcut = parse_hotkey(fkey).unwrap();
            assert_eq!(shortcut.key, code, "Failed for {}", fkey);
        }
    }

    #[test]
    fn test_parse_hotkey_special_keys() {
        assert_eq!(parse_hotkey("Ctrl+Enter").unwrap().key, Code::Enter);
        assert_eq!(parse_hotkey("Ctrl+Tab").unwrap().key, Code::Tab);
        assert_eq!(parse_hotkey("Ctrl+Escape").unwrap().key, Code::Escape);
        assert_eq!(parse_hotkey("Ctrl+Backspace").unwrap().key, Code::Backspace);
        assert_eq!(parse_hotkey("Ctrl+Delete").unwrap().key, Code::Delete);
    }

    #[test]
    fn test_parse_hotkey_empty_fails() {
        assert!(parse_hotkey("").is_err());
    }

    #[test]
    fn test_parse_hotkey_modifiers_only_fails() {
        assert!(parse_hotkey("Ctrl+Shift").is_err());
    }

    #[test]
    fn test_parse_hotkey_case_insensitive() {
        let shortcut1 = parse_hotkey("COMMANDORCONTROL+SHIFT+SPACE").unwrap();
        let shortcut2 = parse_hotkey("commandorcontrol+shift+space").unwrap();
        assert_eq!(shortcut1.key, shortcut2.key);
    }

    #[test]
    fn test_parse_hotkey_alias_cmd() {
        let shortcut = parse_hotkey("Cmd+A").unwrap();
        assert!(has_modifier(&shortcut, Modifiers::SUPER));
    }

    #[test]
    fn test_parse_hotkey_alias_option() {
        let shortcut = parse_hotkey("Option+A").unwrap();
        assert!(has_modifier(&shortcut, Modifiers::ALT));
    }

    // --- Edge cases and validation tests ---

    #[test]
    fn test_parse_hotkey_whitespace_handling() {
        // Spaces around parts should be trimmed
        let shortcut = parse_hotkey("Ctrl + Shift + A").unwrap();
        assert_eq!(shortcut.key, Code::KeyA);
        assert!(has_modifier(&shortcut, Modifiers::CONTROL));
        assert!(has_modifier(&shortcut, Modifiers::SHIFT));
    }

    #[test]
    fn test_parse_hotkey_leading_trailing_whitespace() {
        let shortcut = parse_hotkey("  Ctrl+A  ").unwrap();
        assert_eq!(shortcut.key, Code::KeyA);
    }

    #[test]
    fn test_parse_hotkey_duplicate_modifiers_idempotent() {
        // Duplicate modifiers should not cause errors, flags are OR'd together
        let shortcut = parse_hotkey("Ctrl+Ctrl+Ctrl+A").unwrap();
        assert_eq!(shortcut.key, Code::KeyA);
        assert!(has_modifier(&shortcut, Modifiers::CONTROL));
    }

    #[test]
    fn test_parse_hotkey_all_modifiers_combined() {
        // Test combining multiple modifiers (Meta is rarely used but supported)
        let shortcut = parse_hotkey("CommandOrControl+Shift+Alt+A").unwrap();
        assert_eq!(shortcut.key, Code::KeyA);
        assert!(has_modifier(&shortcut, Modifiers::SUPER));
        assert!(has_modifier(&shortcut, Modifiers::SHIFT));
        assert!(has_modifier(&shortcut, Modifiers::ALT));
    }

    #[test]
    fn test_parse_hotkey_meta_modifier_recognized() {
        // Meta modifier is parsed (used on some Linux desktop environments)
        // Note: The behavior of Modifiers::META may vary by platform
        let shortcut = parse_hotkey("Meta+A").unwrap();
        assert_eq!(shortcut.key, Code::KeyA);
        // Just verify parsing succeeds - Meta may or may not be set depending on platform
    }

    #[test]
    fn test_parse_hotkey_unknown_parts_ignored() {
        // Unknown parts are warned but not fatal if a valid key is present
        let shortcut = parse_hotkey("Ctrl+UnknownModifier+A").unwrap();
        assert_eq!(shortcut.key, Code::KeyA);
        assert!(has_modifier(&shortcut, Modifiers::CONTROL));
    }

    #[test]
    fn test_parse_hotkey_only_unknown_fails() {
        // Only unknown parts = no valid key found
        assert!(parse_hotkey("UnknownKey").is_err());
        assert!(parse_hotkey("FooBar+BazQux").is_err());
    }

    #[test]
    fn test_parse_hotkey_multiple_keys_last_wins() {
        // If multiple valid keys are present, the last one wins
        let shortcut = parse_hotkey("A+B+C").unwrap();
        assert_eq!(shortcut.key, Code::KeyC);
    }

    #[test]
    fn test_parse_hotkey_return_alias() {
        let shortcut = parse_hotkey("Ctrl+Return").unwrap();
        assert_eq!(shortcut.key, Code::Enter);
    }

    #[test]
    fn test_parse_hotkey_esc_alias() {
        let shortcut = parse_hotkey("Ctrl+Esc").unwrap();
        assert_eq!(shortcut.key, Code::Escape);
    }

    #[test]
    fn test_parse_hotkey_super_alias() {
        let shortcut = parse_hotkey("Super+A").unwrap();
        assert!(has_modifier(&shortcut, Modifiers::SUPER));
    }

    #[test]
    fn test_parse_hotkey_cmdorctrl_alias() {
        let shortcut = parse_hotkey("CmdOrCtrl+A").unwrap();
        assert!(has_modifier(&shortcut, Modifiers::SUPER));
    }

    #[test]
    fn test_parse_hotkey_command_alias() {
        let shortcut = parse_hotkey("Command+A").unwrap();
        assert!(has_modifier(&shortcut, Modifiers::SUPER));
    }

    #[test]
    fn test_parse_hotkey_error_message_empty() {
        // Empty string splits to [""] which has one empty part, so "No valid key found"
        let result = parse_hotkey("");
        assert!(result.is_err());
        let err = result.unwrap_err().to_string();
        assert!(err.contains("No valid key found"), "Expected 'No valid key found' but got: {}", err);
    }

    #[test]
    fn test_parse_hotkey_error_message_no_key() {
        let result = parse_hotkey("Ctrl+Shift");
        assert!(result.is_err());
        let err = result.unwrap_err().to_string();
        assert!(err.contains("No valid key found"), "Expected 'No valid key found' but got: {}", err);
    }

    #[test]
    fn test_parse_hotkey_mixed_case_modifiers() {
        // Mixed case should all work
        let test_cases = [
            "CTRL+a", "ctrl+A", "Ctrl+a", "cTrL+A",
            "SHIFT+a", "shift+A", "Shift+a",
            "ALT+a", "alt+A", "Alt+a",
        ];
        for case in test_cases {
            let result = parse_hotkey(case);
            assert!(result.is_ok(), "Failed for case: {}", case);
        }
    }

    #[test]
    fn test_parse_hotkey_single_key_no_modifier() {
        // Single letters without modifiers should work but typically not recommended
        let shortcut = parse_hotkey("A").unwrap();
        assert_eq!(shortcut.key, Code::KeyA);
        assert!(has_no_modifiers(&shortcut));
    }

    #[test]
    fn test_parse_hotkey_plus_only() {
        // Just plus signs should fail (splits into empty parts)
        assert!(parse_hotkey("+").is_err());
        assert!(parse_hotkey("++").is_err());
        assert!(parse_hotkey("+++").is_err());
    }

    #[test]
    fn test_parse_hotkey_empty_part_after_split() {
        // Empty parts from split should be handled gracefully
        let shortcut = parse_hotkey("Ctrl++A").unwrap();
        assert_eq!(shortcut.key, Code::KeyA);
    }

    // --- Tests to verify shortcuts are properly formed ---

    #[test]
    fn test_shortcut_construction() {
        // Verify that Shortcut::new works as expected
        let shortcut = parse_hotkey("Ctrl+A").unwrap();
        assert!(!shortcut.mods.is_empty());
        // Verify the shortcut can be compared for equality
        let shortcut2 = parse_hotkey("Ctrl+A").unwrap();
        assert_eq!(shortcut.key, shortcut2.key);
        assert_eq!(shortcut.mods, shortcut2.mods);
    }

    #[test]
    fn test_all_modifier_aliases_map_correctly() {
        // CommandOrControl, CmdOrCtrl, Command, Cmd, Super all -> SUPER
        for alias in ["CommandOrControl", "CmdOrCtrl", "Command", "Cmd", "Super"] {
            let shortcut = parse_hotkey(&format!("{}+A", alias)).unwrap();
            assert!(has_modifier(&shortcut, Modifiers::SUPER), "Alias {} should map to SUPER", alias);
        }

        // Control, Ctrl -> CONTROL
        for alias in ["Control", "Ctrl"] {
            let shortcut = parse_hotkey(&format!("{}+A", alias)).unwrap();
            assert!(has_modifier(&shortcut, Modifiers::CONTROL), "Alias {} should map to CONTROL", alias);
        }

        // Alt, Option -> ALT
        for alias in ["Alt", "Option"] {
            let shortcut = parse_hotkey(&format!("{}+A", alias)).unwrap();
            assert!(has_modifier(&shortcut, Modifiers::ALT), "Alias {} should map to ALT", alias);
        }
    }

    // --- Tests for key stability ---

    #[test]
    fn test_consistent_parsing() {
        // Parse same hotkey multiple times, should get identical results
        for _ in 0..100 {
            let s1 = parse_hotkey("CommandOrControl+Shift+Space").unwrap();
            let s2 = parse_hotkey("CommandOrControl+Shift+Space").unwrap();
            assert_eq!(s1.key, s2.key);
            assert_eq!(s1.mods, s2.mods);
        }
    }

    #[test]
    fn test_typical_user_hotkeys() {
        // Test hotkeys users commonly configure
        let typical_hotkeys = [
            "CommandOrControl+Shift+Space",  // Default
            "F1", "F2", "F3", "F12",          // Function keys
            "Ctrl+Alt+R",                     // Windows-style
            "Cmd+Shift+V",                    // Mac-style
            "Control+Space",                  // Simple
            "Alt+1", "Alt+2", "Alt+9",        // Number combos
        ];

        for hotkey in typical_hotkeys {
            let result = parse_hotkey(hotkey);
            assert!(result.is_ok(), "Typical hotkey '{}' should parse successfully", hotkey);
        }
    }

    // --- Accessibility permission tests (platform-specific) ---

    #[test]
    fn test_check_accessibility_permission_returns_bool() {
        // This just verifies the function runs without panicking
        let _result = check_accessibility_permission();
    }

    #[test]
    fn test_request_accessibility_permission_returns_result() {
        // On non-macOS, this should return Ok(())
        // On macOS, it would try to open System Preferences (we skip in tests)
        #[cfg(not(target_os = "macos"))]
        {
            let result = request_accessibility_permission();
            assert!(result.is_ok());
        }
    }

    // --- Hotkey validation integration tests ---

    #[test]
    fn test_hotkey_validation_integration() {
        // Test that valid hotkeys pass validation
        assert!(is_valid_hotkey("CommandOrControl+Shift+Space"));
        assert!(is_valid_hotkey("F5"));
        assert!(is_valid_hotkey("Ctrl+Alt+R"));

        // Test that invalid hotkeys fail validation
        assert!(!is_valid_hotkey("Space"));  // No modifier
        assert!(!is_valid_hotkey("A"));       // No modifier
        assert!(!is_valid_hotkey(""));        // Empty
    }

    #[test]
    fn test_default_and_fallback_hotkeys_parse() {
        // Ensure DEFAULT_HOTKEY and FALLBACK_HOTKEY can be parsed
        let default_result = parse_hotkey(DEFAULT_HOTKEY);
        assert!(default_result.is_ok(), "DEFAULT_HOTKEY should parse: {:?}", default_result);

        let fallback_result = parse_hotkey(FALLBACK_HOTKEY);
        assert!(fallback_result.is_ok(), "FALLBACK_HOTKEY should parse: {:?}", fallback_result);
    }

    #[test]
    fn test_default_hotkey_has_correct_structure() {
        let shortcut = parse_hotkey(DEFAULT_HOTKEY).unwrap();
        assert_eq!(shortcut.key, Code::Space);
        assert!(has_modifier(&shortcut, Modifiers::SUPER));
        assert!(has_modifier(&shortcut, Modifiers::SHIFT));
    }

    #[test]
    fn test_fallback_hotkey_has_correct_structure() {
        let shortcut = parse_hotkey(FALLBACK_HOTKEY).unwrap();
        assert_eq!(shortcut.key, Code::KeyR);
        assert!(has_modifier(&shortcut, Modifiers::SUPER));
        assert!(has_modifier(&shortcut, Modifiers::SHIFT));
    }
}
