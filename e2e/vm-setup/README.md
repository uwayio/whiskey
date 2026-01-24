# Linux VM Setup for E2E Testing

This directory contains configuration to run E2E tests locally on macOS using a Linux VM.

## Option 1: Vagrant + VirtualBox (Recommended)

### Prerequisites

```bash
# Install VirtualBox
brew install --cask virtualbox

# Install Vagrant
brew install --cask vagrant
```

### Setup

```bash
cd e2e/vm-setup
vagrant up          # Creates and provisions the VM (first run takes ~10 min)
```

### Run Tests

```bash
vagrant ssh         # SSH into the VM
cd /vagrant         # Project is mounted here
./run-e2e.sh        # Build and run E2E tests
```

### VM Management

```bash
vagrant halt        # Stop the VM
vagrant up          # Start the VM
vagrant destroy     # Delete the VM completely
vagrant provision   # Re-run provisioning scripts
```

## Option 2: Docker (Alternative)

If you prefer Docker over a full VM:

```bash
# Build the Docker image
docker build -t whiskey-e2e -f e2e/vm-setup/Dockerfile .

# Run E2E tests
docker run --rm -v $(pwd):/app whiskey-e2e npm run test:e2e
```

Note: Docker requires `--privileged` or proper security settings for WebDriver.

## Option 3: OrbStack (Fastest on Apple Silicon)

[OrbStack](https://orbstack.dev/) is a fast, lightweight alternative to Docker Desktop on macOS.

```bash
# Install OrbStack
brew install --cask orbstack

# Create an Ubuntu machine
orb create ubuntu whiskey-e2e

# SSH and run tests
orb shell whiskey-e2e
# Then follow the manual setup steps below
```

## Manual Setup (Any Linux)

If you have an existing Linux environment:

```bash
# Install system dependencies
sudo apt-get update
sudo apt-get install -y \
  libgtk-3-dev \
  libwebkit2gtk-4.1-dev \
  libayatana-appindicator3-dev \
  librsvg2-dev \
  libasound2-dev \
  webkit2gtk-driver \
  xvfb

# Install Node.js 20
curl -fsSL https://deb.nodesource.com/setup_20.x | sudo -E bash -
sudo apt-get install -y nodejs

# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env

# Install tauri-driver
cargo install tauri-driver

# Run tests
cd /path/to/whiskey
npm ci
npm run tauri build
xvfb-run --auto-servernum npm run test:e2e
```

## Troubleshooting

### "VT-x is not available"
Enable virtualization in your BIOS/UEFI settings.

### Slow file sync
Add `type: "nfs"` to the synced_folder in Vagrantfile for faster file access.

### Tests timeout
Increase timeouts in `wdio.conf.ts`:
```typescript
waitforTimeout: 30000,
connectionRetryTimeout: 300000,
```

### "webkit2gtk-driver not found"
```bash
sudo apt-get install webkit2gtk-driver
```

### Display issues
Ensure xvfb is running:
```bash
xvfb-run --auto-servernum --server-args="-screen 0 1280x1024x24" npm run test:e2e
```
