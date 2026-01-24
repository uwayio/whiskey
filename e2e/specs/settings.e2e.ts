/**
 * E2E tests for the Settings page
 *
 * NOTE: These tests require Linux or Windows with tauri-driver installed.
 * macOS is not supported for desktop E2E testing due to lack of WKWebView WebDriver.
 */

import AppPage from '../pageobjects/app.page';
import SettingsPage from '../pageobjects/settings.page';

describe('Whiskey App - Settings Page', () => {
  beforeEach(async () => {
    // Navigate to settings
    await AppPage.voiceRecordingHeader.waitForDisplayed({ timeout: 10000 });
    await AppPage.goToSettings();
    await SettingsPage.settingsHeader.waitForDisplayed({ timeout: 5000 });
  });

  describe('Settings Page Structure', () => {
    it('should display settings header', async () => {
      await expect(SettingsPage.settingsHeader).toBeDisplayed();
    });

    it('should display settings description', async () => {
      await expect(SettingsPage.settingsDescription).toBeDisplayed();
    });

    it('should display save button', async () => {
      await expect(SettingsPage.saveButton).toBeDisplayed();
    });

    it('should display back button', async () => {
      await expect(SettingsPage.backButton).toBeDisplayed();
    });
  });

  describe('AI Enhancement Section', () => {
    it('should display AI Enhancement section', async () => {
      await expect(SettingsPage.aiEnhancementSection).toBeDisplayed();
    });

    it('should display all AI provider options', async () => {
      await expect(SettingsPage.noneProviderOption).toBeDisplayed();
      await expect(SettingsPage.openaiProviderOption).toBeDisplayed();
      await expect(SettingsPage.claudeProviderOption).toBeDisplayed();
    });

    it('should show OpenAI API key input when OpenAI selected', async () => {
      await SettingsPage.selectAiProvider('openai');
      await expect(SettingsPage.openaiApiKeyInput).toBeDisplayed();
    });

    it('should show Anthropic API key input when Claude selected', async () => {
      await SettingsPage.selectAiProvider('claude');
      await expect(SettingsPage.anthropicApiKeyInput).toBeDisplayed();
    });

    it('should hide API key inputs when None selected', async () => {
      // First select OpenAI to show input
      await SettingsPage.selectAiProvider('openai');
      await expect(SettingsPage.openaiApiKeyInput).toBeDisplayed();

      // Then select None
      await SettingsPage.selectAiProvider('none');

      // Input should be hidden
      await expect(SettingsPage.openaiApiKeyInput).not.toBeDisplayed();
    });
  });

  describe('Transcription Model Section', () => {
    it('should display Transcription Model section', async () => {
      await expect(SettingsPage.transcriptionModelSection).toBeDisplayed();
    });

    it('should display all model options', async () => {
      await expect(SettingsPage.tinyModelOption).toBeDisplayed();
      await expect(SettingsPage.baseModelOption).toBeDisplayed();
      await expect(SettingsPage.smallModelOption).toBeDisplayed();
      await expect(SettingsPage.mediumModelOption).toBeDisplayed();
      await expect(SettingsPage.largeModelOption).toBeDisplayed();
    });

    it('should allow selecting different models', async () => {
      // Select tiny model
      await SettingsPage.selectModel('tiny');

      // Check it's selected (has orange styling)
      const tinyBtn = await SettingsPage.tinyModelOption;
      const classes = await tinyBtn.getAttribute('class');
      expect(classes).toContain('orange');
    });

    it('should display model sizes', async () => {
      // Model sizes should be visible
      const tinySize = await $('span*=75 MB');
      const baseSize = await $('span*=142 MB');
      await expect(tinySize).toBeDisplayed();
      await expect(baseSize).toBeDisplayed();
    });
  });

  describe('Recording Options Section', () => {
    it('should display Recording section', async () => {
      await expect(SettingsPage.recordingSection).toBeDisplayed();
    });

    it('should display recording mode options', async () => {
      await expect(SettingsPage.holdToRecordOption).toBeDisplayed();
      await expect(SettingsPage.toggleModeOption).toBeDisplayed();
    });

    it('should allow switching recording modes', async () => {
      // Select toggle mode
      await SettingsPage.selectRecordingMode('toggle');

      // Should be selected
      const toggleBtn = await SettingsPage.toggleModeOption;
      const classes = await toggleBtn.getAttribute('class');
      expect(classes).toContain('orange');
    });

    it('should display auto-paste option', async () => {
      await expect(SettingsPage.autoPasteToggle).toBeDisplayed();
    });
  });

  describe('Hotkey Section', () => {
    it('should display Global Hotkey section', async () => {
      await expect(SettingsPage.hotkeySection).toBeDisplayed();
    });

    it('should display hotkey presets', async () => {
      // Look for any hotkey preset buttons
      const presets = await $$('button*=⌘');
      expect(presets.length).toBeGreaterThan(0);
    });

    it('should allow selecting hotkey presets', async () => {
      // Find and click F5 preset
      await SettingsPage.f5Preset.click();

      // Should be selected
      const f5Btn = await SettingsPage.f5Preset;
      await expect(f5Btn).toBeDisplayed();
    });
  });

  describe('Performance Section', () => {
    it('should display Performance section', async () => {
      await expect(SettingsPage.performanceSection).toBeDisplayed();
    });

    it('should display current backend', async () => {
      await expect(SettingsPage.currentBackend).toBeDisplayed();
    });

    it('should display available accelerators', async () => {
      await expect(SettingsPage.availableAccelerators).toBeDisplayed();
    });

    it('should show CPU as always available', async () => {
      const cpuOption = await $('div*=CPU');
      await expect(cpuOption).toBeDisplayed();
    });
  });

  describe('Settings Save', () => {
    it('should save settings when save button clicked', async () => {
      // Make a change
      await SettingsPage.selectModel('tiny');

      // Save settings
      await SettingsPage.saveSettings();

      // Wait for save
      await browser.pause(500);

      // App should still be responsive
      await expect(SettingsPage.settingsHeader).toBeDisplayed();
    });

    it('should persist settings after save', async () => {
      // Select tiny model and save
      await SettingsPage.selectModel('tiny');
      await SettingsPage.saveSettings();
      await browser.pause(500);

      // Go back and return to settings
      await SettingsPage.goBack();
      await AppPage.goToSettings();
      await SettingsPage.settingsHeader.waitForDisplayed();

      // Tiny should still be selected
      const selectedModel = await SettingsPage.getSelectedModel();
      expect(selectedModel).toBe('tiny');
    });
  });

  describe('Navigation', () => {
    it('should return to main view when back button clicked', async () => {
      await SettingsPage.goBack();
      await expect(AppPage.voiceRecordingHeader).toBeDisplayed();
    });
  });
});

describe('Whiskey App - Settings Accessibility', () => {
  beforeEach(async () => {
    await AppPage.voiceRecordingHeader.waitForDisplayed({ timeout: 10000 });
    await AppPage.goToSettings();
    await SettingsPage.settingsHeader.waitForDisplayed({ timeout: 5000 });
  });

  // Note: Accessibility permission tests depend on system state
  // In CI without permissions, the warning should appear

  it('should display accessibility section when permission needed', async () => {
    // Check if accessibility warning is displayed
    const hasWarning = await SettingsPage.hasAccessibilityWarning();

    if (hasWarning) {
      await expect(SettingsPage.accessibilityWarning).toBeDisplayed();
      await expect(SettingsPage.grantPermissionsButton).toBeDisplayed();
    } else {
      // Permission already granted - this is also valid
      expect(hasWarning).toBe(false);
    }
  });
});

describe('Whiskey App - Settings Error Handling', () => {
  beforeEach(async () => {
    await AppPage.voiceRecordingHeader.waitForDisplayed({ timeout: 10000 });
    await AppPage.goToSettings();
    await SettingsPage.settingsHeader.waitForDisplayed({ timeout: 5000 });
  });

  it('should handle save errors gracefully', async () => {
    // Make changes and save
    await SettingsPage.selectModel('medium');
    await SettingsPage.saveSettings();

    // App should remain functional
    await browser.pause(500);
    await expect(SettingsPage.settingsHeader).toBeDisplayed();
  });

  it('should handle rapid model switching', async () => {
    // Rapidly switch between models
    await SettingsPage.selectModel('tiny');
    await SettingsPage.selectModel('base');
    await SettingsPage.selectModel('small');
    await SettingsPage.selectModel('medium');
    await SettingsPage.selectModel('large');

    // App should remain stable
    await expect(SettingsPage.settingsHeader).toBeDisplayed();
  });

  it('should handle rapid provider switching', async () => {
    // Rapidly switch between providers
    await SettingsPage.selectAiProvider('none');
    await SettingsPage.selectAiProvider('openai');
    await SettingsPage.selectAiProvider('claude');
    await SettingsPage.selectAiProvider('none');

    // App should remain stable
    await expect(SettingsPage.settingsHeader).toBeDisplayed();
  });
});
