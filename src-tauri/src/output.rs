use anyhow::Result;
use arboard::Clipboard;

pub fn copy_to_clipboard(text: &str) -> Result<()> {
    let mut clipboard = Clipboard::new()?;
    clipboard.set_text(text)?;
    Ok(())
}

pub fn get_clipboard_text() -> Result<String> {
    let mut clipboard = Clipboard::new()?;
    clipboard.get_text().map_err(|e| e.into())
}

/// Get currently selected text by simulating Cmd+C (macOS) or Ctrl+C (others)
/// Returns the selected text if any, or None if nothing is selected
#[cfg(target_os = "macos")]
pub fn get_selected_text() -> Result<Option<String>> {
    use std::process::Command;

    // Save current clipboard content
    let mut clipboard = Clipboard::new()?;
    let original_clipboard = clipboard.get_text().ok();

    // Simulate Cmd+C to copy selection
    Command::new("osascript")
        .args([
            "-e",
            r#"tell application "System Events" to keystroke "c" using command down"#,
        ])
        .output()?;

    // Small delay to let clipboard update
    std::thread::sleep(std::time::Duration::from_millis(100));

    // Get the new clipboard content
    let mut clipboard = Clipboard::new()?;
    let selected_text = clipboard.get_text().ok();

    // Restore original clipboard if we had content and it changed
    if let Some(ref original) = original_clipboard {
        if selected_text.as_ref() != Some(original) {
            // Only restore if we actually got different content
            let _ = clipboard.set_text(original);
        }
    }

    // If clipboard content didn't change, nothing was selected
    if selected_text == original_clipboard {
        return Ok(None);
    }

    // Filter out empty or whitespace-only selections
    match selected_text {
        Some(text) if !text.trim().is_empty() => Ok(Some(text)),
        _ => Ok(None),
    }
}

#[cfg(target_os = "windows")]
pub fn get_selected_text() -> Result<Option<String>> {
    use std::process::Command;

    let mut clipboard = Clipboard::new()?;
    let original_clipboard = clipboard.get_text().ok();

    // Simulate Ctrl+C
    Command::new("powershell")
        .args([
            "-Command",
            r#"Add-Type -AssemblyName System.Windows.Forms; [System.Windows.Forms.SendKeys]::SendWait('^c')"#,
        ])
        .output()?;

    std::thread::sleep(std::time::Duration::from_millis(100));

    let mut clipboard = Clipboard::new()?;
    let selected_text = clipboard.get_text().ok();

    if let Some(ref original) = original_clipboard {
        if selected_text.as_ref() != Some(original) {
            let _ = clipboard.set_text(original);
        }
    }

    if selected_text == original_clipboard {
        return Ok(None);
    }

    match selected_text {
        Some(text) if !text.trim().is_empty() => Ok(Some(text)),
        _ => Ok(None),
    }
}

#[cfg(target_os = "linux")]
pub fn get_selected_text() -> Result<Option<String>> {
    use std::process::Command;

    let mut clipboard = Clipboard::new()?;
    let original_clipboard = clipboard.get_text().ok();

    // Try xdotool
    let _ = Command::new("xdotool")
        .args(["key", "ctrl+c"])
        .output();

    std::thread::sleep(std::time::Duration::from_millis(100));

    let mut clipboard = Clipboard::new()?;
    let selected_text = clipboard.get_text().ok();

    if let Some(ref original) = original_clipboard {
        if selected_text.as_ref() != Some(original) {
            let _ = clipboard.set_text(original);
        }
    }

    if selected_text == original_clipboard {
        return Ok(None);
    }

    match selected_text {
        Some(text) if !text.trim().is_empty() => Ok(Some(text)),
        _ => Ok(None),
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
pub fn get_selected_text() -> Result<Option<String>> {
    Ok(None)
}

#[cfg(target_os = "macos")]
pub fn simulate_paste() -> Result<()> {
    use std::process::Command;

    // Use osascript to simulate Cmd+V
    Command::new("osascript")
        .args([
            "-e",
            r#"tell application "System Events" to keystroke "v" using command down"#,
        ])
        .output()?;

    Ok(())
}

#[cfg(target_os = "windows")]
pub fn simulate_paste() -> Result<()> {
    use std::process::Command;

    // Use PowerShell to simulate Ctrl+V
    Command::new("powershell")
        .args([
            "-Command",
            r#"Add-Type -AssemblyName System.Windows.Forms; [System.Windows.Forms.SendKeys]::SendWait('^v')"#,
        ])
        .output()?;

    Ok(())
}

#[cfg(target_os = "linux")]
pub fn simulate_paste() -> Result<()> {
    use std::process::Command;

    // Try xdotool first, fall back to xclip
    let result = Command::new("xdotool")
        .args(["key", "ctrl+v"])
        .output();

    if result.is_err() {
        // Fallback: just ensure it's in clipboard, user can paste manually
        eprintln!("xdotool not found, clipboard set but paste not simulated");
    }

    Ok(())
}

#[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
pub fn simulate_paste() -> Result<()> {
    // Unsupported platform, just use clipboard
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    // Note: Clipboard tests require a running display server/GUI environment.
    // In CI or headless environments, these tests may crash (SIGSEGV).
    // Use #[ignore] to skip in automated runs, run manually with --include-ignored

    #[test]
    #[ignore] // Requires display server access
    fn test_copy_to_clipboard() {
        let test_text = "Whiskey test clipboard content";
        let result = copy_to_clipboard(test_text);
        assert!(result.is_ok(), "copy_to_clipboard should succeed");

        // Verify by reading back
        let read_result = get_clipboard_text();
        assert!(read_result.is_ok(), "get_clipboard_text should succeed");
        assert_eq!(read_result.unwrap(), test_text);
    }

    #[test]
    #[ignore] // Requires display server access
    fn test_copy_to_clipboard_unicode() {
        let test_text = "Hello 你好 Whiskey";
        let result = copy_to_clipboard(test_text);
        assert!(result.is_ok(), "copy_to_clipboard should handle unicode");

        let read_result = get_clipboard_text();
        assert!(read_result.is_ok());
        assert_eq!(read_result.unwrap(), test_text);
    }

    #[test]
    #[ignore] // Requires display server access
    fn test_copy_to_clipboard_empty() {
        let result = copy_to_clipboard("");
        assert!(result.is_ok(), "copy_to_clipboard should handle empty string");
    }

    #[test]
    #[ignore] // Requires display server access
    fn test_copy_to_clipboard_multiline() {
        let test_text = "Line 1\nLine 2\nLine 3";
        let result = copy_to_clipboard(test_text);
        assert!(result.is_ok());

        let read_result = get_clipboard_text();
        assert!(read_result.is_ok());
        assert_eq!(read_result.unwrap(), test_text);
    }

    #[test]
    #[ignore] // Requires display server access
    fn test_copy_to_clipboard_special_chars() {
        let test_text = "Special chars: <>&\"'`${}[]";
        let result = copy_to_clipboard(test_text);
        assert!(result.is_ok());

        let read_result = get_clipboard_text();
        assert!(read_result.is_ok());
        assert_eq!(read_result.unwrap(), test_text);
    }

    #[test]
    #[ignore] // Requires display server access
    fn test_get_clipboard_text() {
        // First set known content
        let expected = "Test get clipboard";
        copy_to_clipboard(expected).unwrap();

        let result = get_clipboard_text();
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), expected);
    }

    #[test]
    #[ignore] // Requires GUI access, run manually with --include-ignored
    fn test_simulate_paste_no_panic() {
        // This test just ensures simulate_paste doesn't panic
        let _ = simulate_paste();
    }

    #[test]
    #[ignore] // Requires GUI access, run manually with --include-ignored
    fn test_get_selected_text_no_panic() {
        // This test just ensures get_selected_text doesn't panic
        let _ = get_selected_text();
    }
}
