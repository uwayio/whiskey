#!/bin/bash
set -e

# Start Xvfb in the background
Xvfb :99 -screen 0 1280x1024x24 &
sleep 2

# Install dependencies if node_modules doesn't exist
if [ ! -d "node_modules" ]; then
    echo "Installing npm dependencies..."
    npm ci
fi

# Build if binary doesn't exist
if [ ! -f "src-tauri/target/release/whiskey" ]; then
    echo "Building Tauri app..."
    npm run tauri build
fi

# Run the command passed to docker run
exec "$@"
