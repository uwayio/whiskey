//! Media control module for pausing/resuming media players during recording.
//!
//! This module provides functionality to pause media players (Apple Music, Spotify)
//! when recording starts, and resume them when recording stops. This prevents
//! background audio from interfering with voice transcription.
//!
//! Currently only implemented for macOS. Other platforms provide no-op implementations.

/// Represents which media players were paused when recording started.
/// Used to restore only the apps that were actually playing.
#[derive(Debug, Default, Clone)]
pub struct PausedMedia {
    #[cfg(target_os = "macos")]
    pub apple_music_was_playing: bool,
    #[cfg(target_os = "macos")]
    pub spotify_was_playing: bool,
}

impl PausedMedia {
    /// Returns true if any media was paused
    #[cfg(target_os = "macos")]
    pub fn any_paused(&self) -> bool {
        self.apple_music_was_playing || self.spotify_was_playing
    }

    #[cfg(not(target_os = "macos"))]
    pub fn any_paused(&self) -> bool {
        false
    }
}

// ============================================================================
// macOS implementation
// ============================================================================

#[cfg(target_os = "macos")]
mod macos {
    use super::PausedMedia;
    use log::{debug, warn};
    use std::process::Command;

    /// Check if Apple Music is currently playing
    fn is_apple_music_playing() -> bool {
        let script = r#"
            tell application "System Events"
                if not (exists process "Music") then
                    return "not_running"
                end if
            end tell
            tell application "Music"
                if player state is playing then
                    return "playing"
                else
                    return "not_playing"
                end if
            end tell
        "#;

        match run_applescript(script) {
            Ok(output) => {
                let result = output.trim();
                debug!("[media_control] Apple Music state: {}", result);
                result == "playing"
            }
            Err(e) => {
                debug!("[media_control] Failed to check Apple Music state: {}", e);
                false
            }
        }
    }

    /// Check if Spotify is currently playing
    fn is_spotify_playing() -> bool {
        let script = r#"
            tell application "System Events"
                if not (exists process "Spotify") then
                    return "not_running"
                end if
            end tell
            tell application "Spotify"
                if player state is playing then
                    return "playing"
                else
                    return "not_playing"
                end if
            end tell
        "#;

        match run_applescript(script) {
            Ok(output) => {
                let result = output.trim();
                debug!("[media_control] Spotify state: {}", result);
                result == "playing"
            }
            Err(e) => {
                debug!("[media_control] Failed to check Spotify state: {}", e);
                false
            }
        }
    }

    /// Pause Apple Music if it's playing
    fn pause_apple_music() -> bool {
        let script = r#"
            tell application "System Events"
                if not (exists process "Music") then
                    return "not_running"
                end if
            end tell
            tell application "Music"
                if player state is playing then
                    pause
                    return "paused"
                else
                    return "not_playing"
                end if
            end tell
        "#;

        match run_applescript(script) {
            Ok(output) => {
                let result = output.trim();
                debug!("[media_control] Apple Music pause result: {}", result);
                result == "paused"
            }
            Err(e) => {
                warn!("[media_control] Failed to pause Apple Music: {}", e);
                false
            }
        }
    }

    /// Pause Spotify if it's playing
    fn pause_spotify() -> bool {
        let script = r#"
            tell application "System Events"
                if not (exists process "Spotify") then
                    return "not_running"
                end if
            end tell
            tell application "Spotify"
                if player state is playing then
                    pause
                    return "paused"
                else
                    return "not_playing"
                end if
            end tell
        "#;

        match run_applescript(script) {
            Ok(output) => {
                let result = output.trim();
                debug!("[media_control] Spotify pause result: {}", result);
                result == "paused"
            }
            Err(e) => {
                warn!("[media_control] Failed to pause Spotify: {}", e);
                false
            }
        }
    }

    /// Resume Apple Music playback
    fn resume_apple_music() {
        let script = r#"
            tell application "System Events"
                if not (exists process "Music") then
                    return "not_running"
                end if
            end tell
            tell application "Music"
                play
                return "resumed"
            end tell
        "#;

        match run_applescript(script) {
            Ok(output) => {
                debug!("[media_control] Apple Music resume result: {}", output.trim());
            }
            Err(e) => {
                // Don't error out on resume failure - user can manually resume
                warn!("[media_control] Failed to resume Apple Music: {}", e);
            }
        }
    }

    /// Resume Spotify playback
    fn resume_spotify() {
        let script = r#"
            tell application "System Events"
                if not (exists process "Spotify") then
                    return "not_running"
                end if
            end tell
            tell application "Spotify"
                play
                return "resumed"
            end tell
        "#;

        match run_applescript(script) {
            Ok(output) => {
                debug!("[media_control] Spotify resume result: {}", output.trim());
            }
            Err(e) => {
                // Don't error out on resume failure - user can manually resume
                warn!("[media_control] Failed to resume Spotify: {}", e);
            }
        }
    }

    /// Run an AppleScript and return its output
    pub fn run_applescript(script: &str) -> Result<String, String> {
        let output = Command::new("osascript")
            .arg("-e")
            .arg(script)
            .output()
            .map_err(|e| format!("Failed to execute osascript: {}", e))?;

        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).to_string())
        } else {
            Err(String::from_utf8_lossy(&output.stderr).to_string())
        }
    }

    /// Pause all playing media players and return which ones were paused.
    /// Call this when recording starts.
    pub fn pause_media_players() -> PausedMedia {
        debug!("[media_control] Pausing media players...");

        let mut paused = PausedMedia::default();

        // Check and pause Apple Music
        if is_apple_music_playing() {
            paused.apple_music_was_playing = pause_apple_music();
        }

        // Check and pause Spotify
        if is_spotify_playing() {
            paused.spotify_was_playing = pause_spotify();
        }

        if paused.any_paused() {
            debug!(
                "[media_control] Paused media - Apple Music: {}, Spotify: {}",
                paused.apple_music_was_playing, paused.spotify_was_playing
            );
        } else {
            debug!("[media_control] No media players were playing");
        }

        paused
    }

    /// Resume media players that were paused when recording started.
    /// Call this when recording stops.
    pub fn resume_media_players(paused: &PausedMedia) {
        if !paused.any_paused() {
            debug!("[media_control] No media players to resume");
            return;
        }

        debug!("[media_control] Resuming media players...");

        if paused.apple_music_was_playing {
            resume_apple_music();
        }

        if paused.spotify_was_playing {
            resume_spotify();
        }
    }
}

// ============================================================================
// Non-macOS no-op implementation
// ============================================================================

#[cfg(not(target_os = "macos"))]
mod other {
    use super::PausedMedia;

    /// No-op: Pause all playing media players.
    /// On non-macOS platforms, this does nothing and returns an empty PausedMedia.
    pub fn pause_media_players() -> PausedMedia {
        PausedMedia::default()
    }

    /// No-op: Resume media players.
    /// On non-macOS platforms, this does nothing.
    pub fn resume_media_players(_paused: &PausedMedia) {
        // No-op on non-macOS platforms
    }
}

// ============================================================================
// Public API - delegates to platform-specific implementation
// ============================================================================

/// Pause all playing media players and return which ones were paused.
/// Call this when recording starts.
#[cfg(target_os = "macos")]
pub fn pause_media_players() -> PausedMedia {
    macos::pause_media_players()
}

#[cfg(not(target_os = "macos"))]
pub fn pause_media_players() -> PausedMedia {
    other::pause_media_players()
}

/// Resume media players that were paused when recording started.
/// Call this when recording stops.
#[cfg(target_os = "macos")]
pub fn resume_media_players(paused: &PausedMedia) {
    macos::resume_media_players(paused)
}

#[cfg(not(target_os = "macos"))]
pub fn resume_media_players(paused: &PausedMedia) {
    other::resume_media_players(paused)
}

// ============================================================================
// Tests (macOS only)
// ============================================================================

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;

    #[test]
    fn test_paused_media_default() {
        let paused = PausedMedia::default();
        assert!(!paused.apple_music_was_playing);
        assert!(!paused.spotify_was_playing);
        assert!(!paused.any_paused());
    }

    #[test]
    fn test_paused_media_any_paused() {
        let mut paused = PausedMedia::default();
        assert!(!paused.any_paused());

        paused.apple_music_was_playing = true;
        assert!(paused.any_paused());

        paused.apple_music_was_playing = false;
        paused.spotify_was_playing = true;
        assert!(paused.any_paused());

        paused.apple_music_was_playing = true;
        assert!(paused.any_paused());
    }

    #[test]
    fn test_run_applescript_echo() {
        // Test that we can run a simple AppleScript
        let result = macos::run_applescript(r#"return "hello""#);
        assert!(result.is_ok());
        assert_eq!(result.unwrap().trim(), "hello");
    }

    #[test]
    fn test_run_applescript_invalid() {
        // Test that invalid AppleScript returns an error
        let result = macos::run_applescript("this is not valid applescript");
        assert!(result.is_err());
    }

    // Note: The following tests interact with actual media players
    // They are marked with #[ignore] to avoid side effects during normal test runs
    // Run with: cargo test --package whiskey -- --ignored

    #[test]
    #[ignore]
    fn test_pause_and_resume_cycle() {
        // This test requires media players to be running
        // It will pause and resume them
        let paused = pause_media_players();
        println!("Paused: {:?}", paused);

        // Wait a moment
        std::thread::sleep(std::time::Duration::from_secs(1));

        resume_media_players(&paused);
        println!("Resumed");
    }
}

#[cfg(all(test, not(target_os = "macos")))]
mod tests {
    use super::*;

    #[test]
    fn test_paused_media_default() {
        let paused = PausedMedia::default();
        assert!(!paused.any_paused());
    }

    #[test]
    fn test_noop_pause_resume() {
        let paused = pause_media_players();
        assert!(!paused.any_paused());
        resume_media_players(&paused); // Should not panic
    }
}
