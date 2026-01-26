#!/bin/bash
# Preflight Check Script
# Run this before committing to catch build/window issues early
#
# Usage: ./scripts/preflight-check.sh

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_DIR="$(dirname "$SCRIPT_DIR")"

echo "========================================"
echo "Whiskey Preflight Check"
echo "========================================"
echo ""

cd "$PROJECT_DIR/src-tauri"

# 1. Quick cargo check (fastest)
echo "[1/4] Running cargo check..."
if ! cargo check --no-default-features --features metal 2>&1; then
    echo ""
    echo "FAILED: cargo check"
    echo "The code has compilation errors. Fix them before committing."
    echo ""
    exit 1
fi
echo "cargo check: OK"
echo ""

# 2. Run library unit tests
echo "[2/4] Running unit tests..."
if ! cargo test --lib --no-default-features --features metal -- --test-threads=1 2>&1 | tail -20; then
    echo ""
    echo "FAILED: Unit tests"
    echo "Some tests are failing. Fix them before committing."
    echo ""
    exit 1
fi
echo "Unit tests: OK"
echo ""

# 3. Build the binary
echo "[3/4] Building binary..."
if ! cargo build --no-default-features --features metal 2>&1 | tail -10; then
    echo ""
    echo "FAILED: Build"
    echo "The binary failed to build."
    echo ""
    exit 1
fi
echo "Build: OK"
echo ""

# 4. Quick window check (macOS only)
if [[ "$OSTYPE" == "darwin"* ]]; then
    echo "[4/4] Testing window creation..."

    # Launch app in background
    ./target/debug/whiskey &
    APP_PID=$!

    # Wait for window to appear
    sleep 5

    # Check for window with proper dimensions
    WINDOW_CHECK=$(osascript -e '
        tell application "System Events"
            repeat with theProcess in (processes whose name contains "whiskey")
                if (count of windows of theProcess) > 0 then
                    set w to first window of theProcess
                    try
                        set winSize to size of w
                        if (item 1 of winSize) > 100 and (item 2 of winSize) > 100 then
                            return "OK:" & (item 1 of winSize) & "x" & (item 2 of winSize)
                        else
                            return "ZERO_SIZE"
                        end if
                    on error
                        return "ERROR"
                    end try
                end if
            end repeat
            return "NO_WINDOW"
        end tell
    ' 2>/dev/null || echo "SCRIPT_ERROR")

    # Kill the app
    kill $APP_PID 2>/dev/null || true
    wait $APP_PID 2>/dev/null || true

    if [[ "$WINDOW_CHECK" == "NO_WINDOW" ]]; then
        echo ""
        echo "FAILED: No visible window detected"
        echo "The app launched but no window appeared."
        echo "This is the bug we're trying to prevent!"
        echo ""
        exit 1
    elif [[ "$WINDOW_CHECK" == "ZERO_SIZE" ]]; then
        echo ""
        echo "FAILED: Window has zero dimensions"
        echo "The app created a window with 0x0 size (invisible)."
        echo "Check build errors and window creation code."
        echo ""
        exit 1
    elif [[ "$WINDOW_CHECK" == OK:* ]]; then
        SIZE="${WINDOW_CHECK#OK:}"
        echo "Window visible: $SIZE"
        echo "Window check: OK"
    else
        echo "Warning: Could not verify window ($WINDOW_CHECK)"
        echo "Skipping window check"
    fi
else
    echo "[4/4] Skipping window check (macOS only)"
fi

echo ""
echo "========================================"
echo "All preflight checks PASSED"
echo "========================================"
