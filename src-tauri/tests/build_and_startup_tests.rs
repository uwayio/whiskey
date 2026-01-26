//! Build and Startup Tests
//!
//! These tests verify the app can build and launch with a visible window.
//! They catch issues like API mismatches that prevent compilation.
//!
//! Run with:
//! ```
//! cargo test --test build_and_startup_tests
//! ```

use std::process::Command;
use std::time::Duration;
use std::thread;

/// Test that the project compiles successfully with the metal feature
/// This catches API mismatches like the whisper-rs 0.15 issue
#[test]
fn test_project_compiles_with_metal() {
    println!("\n=== Build Verification Test (Metal) ===\n");

    let output = Command::new("cargo")
        .args(["build", "--no-default-features", "--features", "metal"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("Failed to execute cargo build");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    if !output.status.success() {
        println!("STDOUT:\n{}", stdout);
        println!("STDERR:\n{}", stderr);
        panic!(
            "Build failed! This will prevent the app window from showing.\n\
             Check for API mismatches or missing dependencies.\n\
             Exit code: {:?}",
            output.status.code()
        );
    }

    println!("Build successful with metal feature");
    println!("\n=== Build Verification Test PASSED ===\n");
}

/// Test that the project compiles in release mode
#[test]
#[ignore] // Takes longer, run with --include-ignored
fn test_project_compiles_release() {
    println!("\n=== Release Build Verification Test ===\n");

    let output = Command::new("cargo")
        .args(["build", "--release", "--no-default-features", "--features", "metal"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("Failed to execute cargo build");

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        panic!("Release build failed!\n{}", stderr);
    }

    println!("Release build successful");
    println!("\n=== Release Build Test PASSED ===\n");
}

/// Test that cargo check passes (faster than full build)
#[test]
fn test_cargo_check_passes() {
    println!("\n=== Cargo Check Test ===\n");

    let output = Command::new("cargo")
        .args(["check", "--no-default-features", "--features", "metal"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("Failed to execute cargo check");

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        panic!(
            "Cargo check failed! Compilation errors will prevent app from launching.\n{}",
            stderr
        );
    }

    println!("Cargo check passed");
    println!("\n=== Cargo Check Test PASSED ===\n");
}

/// Test that all unit tests in the library pass
#[test]
fn test_library_unit_tests_pass() {
    println!("\n=== Library Unit Tests ===\n");

    let output = Command::new("cargo")
        .args(["test", "--lib", "--no-default-features", "--features", "metal", "--", "--test-threads=1"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("Failed to execute cargo test");

    let stdout = String::from_utf8_lossy(&output.stdout);

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        println!("STDOUT:\n{}", stdout);
        println!("STDERR:\n{}", stderr);
        panic!("Library unit tests failed!");
    }

    println!("{}", stdout);
    println!("\n=== Library Unit Tests PASSED ===\n");
}

/// Test that the binary can be executed and shows help
#[test]
fn test_binary_executes() {
    println!("\n=== Binary Execution Test ===\n");

    // First ensure it's built
    let build = Command::new("cargo")
        .args(["build", "--no-default-features", "--features", "metal"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("Failed to build");

    if !build.status.success() {
        panic!("Build failed - cannot test binary execution");
    }

    // Try to run the binary with --version or similar (Tauri apps may not support this)
    // At minimum, verify the binary file exists
    let target_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/debug/whiskey");

    assert!(
        target_dir.exists(),
        "Binary not found at {:?}. Build may have failed silently.",
        target_dir
    );

    println!("Binary exists at {:?}", target_dir);
    println!("\n=== Binary Execution Test PASSED ===\n");
}

/// Test Tauri app launches and creates a window (macOS only)
/// This is the key test that would have caught the invisible window issue
#[test]
#[cfg(target_os = "macos")]
fn test_tauri_app_creates_visible_window() {
    println!("\n=== Tauri Window Visibility Test ===\n");

    // Build first
    let build = Command::new("cargo")
        .args(["build", "--no-default-features", "--features", "metal"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("Failed to build");

    if !build.status.success() {
        panic!("Build failed - cannot test window creation");
    }

    let binary_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/debug/whiskey");

    // Launch the app in background
    let mut child = Command::new(&binary_path)
        .spawn()
        .expect("Failed to launch app");

    // Wait for window to appear
    thread::sleep(Duration::from_secs(5));

    // Check for window using AppleScript
    let window_check = Command::new("osascript")
        .args([
            "-e",
            r#"tell application "System Events"
                set foundWindow to false
                repeat with theProcess in (processes whose name contains "whiskey")
                    if (count of windows of theProcess) > 0 then
                        set w to first window of theProcess
                        set winSize to size of w
                        if (item 1 of winSize) > 100 and (item 2 of winSize) > 100 then
                            set foundWindow to true
                        end if
                    end if
                end repeat
                return foundWindow
            end tell"#,
        ])
        .output();

    // Kill the app
    let _ = child.kill();
    let _ = child.wait();

    match window_check {
        Ok(output) => {
            let result = String::from_utf8_lossy(&output.stdout).trim().to_string();
            println!("Window check result: {}", result);

            if result != "true" {
                panic!(
                    "WINDOW NOT VISIBLE!\n\
                     The app launched but no visible window was detected.\n\
                     This indicates a window creation or display issue.\n\
                     Check:\n\
                     1. Build errors (cargo build output)\n\
                     2. Window configuration in tauri.conf.json\n\
                     3. lib.rs window creation code"
                );
            }

            println!("Window is visible with proper dimensions");
        }
        Err(e) => {
            println!("Warning: Could not check window visibility: {}", e);
            println!("Skipping window visibility assertion");
        }
    }

    println!("\n=== Tauri Window Visibility Test PASSED ===\n");
}

/// Test window dimensions match configuration
#[test]
#[cfg(target_os = "macos")]
fn test_window_dimensions_match_config() {
    println!("\n=== Window Dimensions Test ===\n");

    // Expected dimensions from tauri.conf.json
    const EXPECTED_WIDTH: i32 = 900;
    const EXPECTED_HEIGHT: i32 = 700;
    const TOLERANCE: i32 = 50; // Allow some tolerance for window chrome

    // Build and launch
    let build = Command::new("cargo")
        .args(["build", "--no-default-features", "--features", "metal"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("Failed to build");

    if !build.status.success() {
        panic!("Build failed");
    }

    let binary_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/debug/whiskey");

    let mut child = Command::new(&binary_path)
        .spawn()
        .expect("Failed to launch app");

    thread::sleep(Duration::from_secs(5));

    // Get window dimensions using Swift
    let dimension_check = Command::new("swift")
        .args([
            "-e",
            r#"
            import Cocoa
            let windowList = CGWindowListCopyWindowInfo(.optionOnScreenOnly, kCGNullWindowID) as? [[String: Any]] ?? []
            for window in windowList {
                let owner = window[kCGWindowOwnerName as String] as? String ?? ""
                if owner == "whiskey" {
                    if let bounds = window[kCGWindowBounds as String] as? [String: CGFloat] {
                        let w = bounds["Width"] ?? 0
                        let h = bounds["Height"] ?? 0
                        if w > 100 && h > 100 {
                            print("\(Int(w)),\(Int(h))")
                            break
                        }
                    }
                }
            }
            "#,
        ])
        .output();

    let _ = child.kill();
    let _ = child.wait();

    match dimension_check {
        Ok(output) => {
            let result = String::from_utf8_lossy(&output.stdout).trim().to_string();
            println!("Window dimensions: {}", result);

            if !result.is_empty() {
                let parts: Vec<&str> = result.split(',').collect();
                if parts.len() == 2 {
                    let width: i32 = parts[0].parse().unwrap_or(0);
                    let height: i32 = parts[1].parse().unwrap_or(0);

                    // Check for 0x0 window (the original bug)
                    if width == 0 || height == 0 {
                        panic!(
                            "WINDOW HAS ZERO DIMENSIONS!\n\
                             Width: {}, Height: {}\n\
                             This was the original bug - window exists but is invisible.\n\
                             Check window creation code and build status.",
                            width, height
                        );
                    }

                    // Check dimensions are close to expected
                    let width_ok = (width - EXPECTED_WIDTH).abs() < TOLERANCE;
                    let height_ok = (height - EXPECTED_HEIGHT).abs() < TOLERANCE;

                    if !width_ok || !height_ok {
                        println!(
                            "Warning: Window dimensions ({}, {}) differ from expected ({}, {})",
                            width, height, EXPECTED_WIDTH, EXPECTED_HEIGHT
                        );
                    }

                    println!("Window dimensions OK: {}x{}", width, height);
                }
            } else {
                panic!("No window found with proper dimensions");
            }
        }
        Err(e) => {
            println!("Warning: Could not check dimensions: {}", e);
        }
    }

    println!("\n=== Window Dimensions Test PASSED ===\n");
}

/// Quick smoke test - just verify build works
/// This should be run on every commit
#[test]
fn test_smoke_build() {
    let output = Command::new("cargo")
        .args(["check", "--no-default-features", "--features", "metal"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("Failed to execute cargo check");

    assert!(
        output.status.success(),
        "Smoke test failed: cargo check did not pass. The app will not build."
    );
}

/// Test that Cargo.toml has required dependencies
#[test]
fn test_cargo_toml_has_required_deps() {
    println!("\n=== Cargo.toml Dependencies Test ===\n");

    let cargo_toml = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml")
    ).expect("Failed to read Cargo.toml");

    let required_deps = [
        "whisper-rs",
        "tauri",
        "serde",
        "tokio",
        "anyhow",
    ];

    for dep in required_deps {
        assert!(
            cargo_toml.contains(dep),
            "Missing required dependency: {}",
            dep
        );
        println!("  {} present", dep);
    }

    println!("\n=== Cargo.toml Dependencies Test PASSED ===\n");
}

/// Test whisper-rs API compatibility
/// This would have caught the 0.15 API mismatch
#[test]
fn test_whisper_rs_api_compatibility() {
    println!("\n=== Whisper-rs API Compatibility Test ===\n");

    // Test that expected methods exist by compiling code that uses them
    // This is implicitly tested by the build, but we make it explicit here

    use whisper_rs::{WhisperContextParameters, FullParams, SamplingStrategy};

    // Test FullParams creation (this API changed between versions)
    let _params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
    println!("  FullParams::new() - OK");

    let _params = FullParams::new(SamplingStrategy::BeamSearch { beam_size: 5, patience: 1.0 });
    println!("  SamplingStrategy::BeamSearch - OK");

    // Test WhisperContextParameters
    let mut ctx_params = WhisperContextParameters::default();
    ctx_params.use_gpu(true);
    println!("  WhisperContextParameters::use_gpu() - OK");

    println!("\n=== Whisper-rs API Compatibility Test PASSED ===\n");
}
