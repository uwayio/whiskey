#!/bin/bash
# Run E2E tests in the Linux VM
# Usage: ./run-e2e.sh

set -e

echo "=== Whiskey E2E Test Runner ==="

# Ensure we're in the project root
cd /vagrant

# Source Rust environment
source $HOME/.cargo/env

echo "=== Installing npm dependencies ==="
npm ci

echo "=== Building Tauri app ==="
npm run tauri build

echo "=== Running E2E tests with xvfb ==="
xvfb-run --auto-servernum --server-args="-screen 0 1280x1024x24" npm run test:e2e

echo "=== E2E tests complete! ==="
