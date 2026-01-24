# E2E Testing for Whiskey

## Platform Support

| Platform | Support | Driver |
|----------|---------|--------|
| Linux | Full | webkit2gtk-driver via tauri-driver |
| Windows | Full | Microsoft Edge WebDriver via tauri-driver |
| macOS | Not Supported | No WebDriver for WKWebView |

### Why macOS E2E is Not Supported

Tauri uses WKWebView on macOS, which Apple does not provide a WebDriver implementation for. This is a fundamental platform limitation, not a Tauri limitation.

## Testing Strategy

### On macOS (Local Development)

Use **Vitest + @tauri-apps/api mocks** for frontend integration testing:
- All frontend logic is testable
- Tauri IPC calls are mocked
- Fast and reliable

Run with:
```bash
npm test
```

### On Linux/Windows (CI)

Use **WebdriverIO + tauri-driver** for full E2E testing:
- Real browser automation
- Full Tauri window interaction
- System-level testing

Run with:
```bash
npm run test:e2e
```

## Setup

### Prerequisites (Linux)

```bash
# Install WebKitGTK WebDriver
sudo apt install webkit2gtk-driver

# Install tauri-driver
cargo install tauri-driver
```

### Prerequisites (Windows)

```bash
# Install Microsoft Edge WebDriver (version should match Edge version)
# Download from: https://developer.microsoft.com/microsoft-edge/tools/webdriver/

# Install tauri-driver
cargo install tauri-driver
```

## Test Structure

```
e2e/
├── README.md           # This file
├── wdio.conf.ts        # WebdriverIO configuration
├── specs/              # E2E test specifications
│   ├── app.e2e.ts      # Main app workflow tests
│   ├── settings.e2e.ts # Settings page tests
│   └── recording.e2e.ts# Recording workflow tests
└── pageobjects/        # Page Object Model
    ├── app.page.ts
    └── settings.page.ts
```

## Writing Tests

### Page Object Pattern

```typescript
// pageobjects/app.page.ts
class AppPage {
  get recordButton() { return $('[data-testid="record-button"]'); }

  async clickRecord() {
    await this.recordButton.click();
  }
}
```

### Test Specs

```typescript
// specs/app.e2e.ts
import AppPage from '../pageobjects/app.page';

describe('Whiskey App', () => {
  it('should start recording when button clicked', async () => {
    const app = new AppPage();
    await app.clickRecord();
    await expect(app.recordButton).toHaveClass('recording');
  });
});
```

## CI Configuration

Add to your GitHub Actions workflow:

```yaml
e2e-test:
  runs-on: ubuntu-latest
  steps:
    - uses: actions/checkout@v4

    - name: Install dependencies
      run: |
        sudo apt-get update
        sudo apt-get install -y webkit2gtk-driver
        cargo install tauri-driver
        npm ci

    - name: Build app
      run: npm run tauri build

    - name: Run E2E tests
      run: npm run test:e2e
```

## Troubleshooting

### "tauri-driver not found"
```bash
cargo install tauri-driver
```

### "webkit2gtk-driver not found" (Linux)
```bash
sudo apt install webkit2gtk-driver
```

### Tests timeout on first run
The first run may be slow due to WebKit initialization. Increase timeout in wdio.conf.ts.
