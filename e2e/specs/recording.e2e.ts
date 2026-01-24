/**
 * E2E tests for the Recording workflow
 *
 * NOTE: These tests require Linux or Windows with tauri-driver installed.
 * macOS is not supported for desktop E2E testing due to lack of WKWebView WebDriver.
 *
 * These tests focus on the user journey for recording and transcription.
 */

import AppPage from '../pageobjects/app.page';
import SettingsPage from '../pageobjects/settings.page';

describe('Whiskey App - Complete Recording Journey', () => {
  beforeEach(async () => {
    await AppPage.voiceRecordingHeader.waitForDisplayed({ timeout: 10000 });
  });

  describe('First-Time User Experience', () => {
    it('should show all UI elements for new users', async () => {
      // New user sees main view
      await expect(AppPage.voiceRecordingHeader).toBeDisplayed();

      // Stats show zero
      const count = await AppPage.getRecordingsCount();
      expect(count).toBe('0');

      // Quick tips are visible
      await expect(AppPage.promptModeTip).toBeDisplayed();
      await expect(AppPage.aiEnhancementTip).toBeDisplayed();
      await expect(AppPage.autoPasteTip).toBeDisplayed();

      // Record button is prominent
      await expect(AppPage.recordButton).toBeDisplayed();
    });

    it('should provide clear navigation options', async () => {
      // Settings button visible
      await expect(AppPage.settingsButton).toBeDisplayed();

      // History button visible
      await expect(AppPage.historyButton).toBeDisplayed();
    });
  });

  describe('Settings Configuration Flow', () => {
    it('should allow complete settings configuration', async () => {
      // Navigate to settings
      await AppPage.goToSettings();
      await SettingsPage.settingsHeader.waitForDisplayed();

      // Configure AI provider
      await SettingsPage.selectAiProvider('none');

      // Select model
      await SettingsPage.selectModel('base');

      // Select recording mode
      await SettingsPage.selectRecordingMode('hold');

      // Save settings
      await SettingsPage.saveSettings();

      // Return to main view
      await SettingsPage.goBack();
      await expect(AppPage.voiceRecordingHeader).toBeDisplayed();
    });

    it('should remember settings across navigation', async () => {
      // Configure settings
      await AppPage.goToSettings();
      await SettingsPage.selectModel('small');
      await SettingsPage.saveSettings();
      await SettingsPage.goBack();

      // Navigate to history and back
      await AppPage.goToHistory();
      await browser.pause(300);

      // Go back to main then to settings
      const backBtn = await $('button*=Back');
      if (await backBtn.isDisplayed()) {
        await backBtn.click();
      }
      await AppPage.goToSettings();

      // Model should still be small
      await SettingsPage.settingsHeader.waitForDisplayed();
      const selectedModel = await SettingsPage.getSelectedModel();
      expect(selectedModel).toBe('small');
    });
  });

  describe('Recording Interaction Patterns', () => {
    it('should support click-and-hold interaction', async () => {
      const button = await AppPage.recordButton;

      // Hold the button
      await browser.performActions([
        {
          type: 'pointer',
          id: 'mouse',
          parameters: { pointerType: 'mouse' },
          actions: [
            { type: 'pointerMove', origin: button, x: 0, y: 0 },
            { type: 'pointerDown', button: 0 },
            { type: 'pause', duration: 1000 }, // Hold for 1 second
            { type: 'pointerUp', button: 0 },
          ],
        },
      ]);

      // App should remain stable
      await browser.pause(500);
      await expect(AppPage.voiceRecordingHeader).toBeDisplayed();
    });

    it('should handle rapid click attempts', async () => {
      const button = await AppPage.recordButton;

      // Rapid clicks
      for (let i = 0; i < 5; i++) {
        await button.click();
        await browser.pause(100);
      }

      // App should remain stable
      await expect(AppPage.voiceRecordingHeader).toBeDisplayed();
    });
  });

  describe('History View', () => {
    it('should navigate to history view', async () => {
      await AppPage.goToHistory();

      // Should show history view
      const historyDesc = await $('p*=Your recent transcriptions');
      await expect(historyDesc).toBeDisplayed();
    });

    it('should show empty state for new users', async () => {
      await AppPage.goToHistory();

      // New users should see empty or minimal history
      const historyView = await $('div*=History');
      await expect(historyView).toBeDisplayed();
    });

    it('should allow returning from history', async () => {
      await AppPage.goToHistory();

      // Find back button or home navigation
      const backBtn = await $('button*=Back');
      if (await backBtn.isDisplayed()) {
        await backBtn.click();
      } else {
        // Try home button
        await AppPage.homeButton.click();
      }

      await expect(AppPage.voiceRecordingHeader).toBeDisplayed();
    });
  });

  describe('Performance and Stability', () => {
    it('should handle navigation stress test', async () => {
      // Rapidly navigate between views
      for (let i = 0; i < 3; i++) {
        await AppPage.goToSettings();
        await SettingsPage.settingsHeader.waitForDisplayed();
        await SettingsPage.goBack();
        await AppPage.voiceRecordingHeader.waitForDisplayed();

        await AppPage.goToHistory();
        await browser.pause(300);
        const backBtn = await $('button*=Back');
        if (await backBtn.isDisplayed()) {
          await backBtn.click();
        }
        await AppPage.voiceRecordingHeader.waitForDisplayed();
      }

      // App should be stable
      await expect(AppPage.recordButton).toBeDisplayed();
    });

    it('should maintain responsive UI during model selection', async () => {
      await AppPage.goToSettings();

      // Select each model
      const models: Array<'tiny' | 'base' | 'small' | 'medium' | 'large'> = [
        'tiny',
        'base',
        'small',
        'medium',
        'large',
      ];

      for (const model of models) {
        await SettingsPage.selectModel(model);
        // UI should remain responsive
        await expect(SettingsPage.saveButton).toBeDisplayed();
      }

      await SettingsPage.goBack();
      await expect(AppPage.voiceRecordingHeader).toBeDisplayed();
    });
  });
});

describe('Whiskey App - Test Transcription Feature', () => {
  beforeEach(async () => {
    await AppPage.voiceRecordingHeader.waitForDisplayed({ timeout: 10000 });
  });

  it('should have test transcription button visible', async () => {
    await expect(AppPage.testTranscriptionButton).toBeDisplayed();
  });

  it('should run test transcription without crashing', async () => {
    await AppPage.runTestTranscription();

    // Wait for any processing
    await browser.pause(3000);

    // App should still be fully functional
    await expect(AppPage.voiceRecordingHeader).toBeDisplayed();
    await expect(AppPage.recordButton).toBeDisplayed();
    await expect(AppPage.testTranscriptionButton).toBeDisplayed();
  });

  it('should maintain stats display after test transcription', async () => {
    await AppPage.runTestTranscription();
    await browser.pause(2000);

    // Stats should still be visible
    await expect(AppPage.recordingsStatCard).toBeDisplayed();
    await expect(AppPage.totalTimeStatCard).toBeDisplayed();
    await expect(AppPage.wordsStatCard).toBeDisplayed();
    await expect(AppPage.speedStatCard).toBeDisplayed();
  });
});

describe('Whiskey App - Keyboard Interaction', () => {
  beforeEach(async () => {
    await AppPage.voiceRecordingHeader.waitForDisplayed({ timeout: 10000 });
  });

  it('should handle keyboard focus on record button', async () => {
    const button = await AppPage.recordButton;

    // Tab to button (if tabbable)
    await browser.keys(['Tab']);

    // App should remain stable
    await expect(AppPage.voiceRecordingHeader).toBeDisplayed();
  });

  it('should handle Escape key gracefully', async () => {
    // Press Escape
    await browser.keys(['Escape']);

    // App should remain on main view
    await expect(AppPage.voiceRecordingHeader).toBeDisplayed();
  });

  it('should handle Enter key on focused elements', async () => {
    // Tab to a button and press Enter
    await browser.keys(['Tab', 'Enter']);

    // Wait for any action
    await browser.pause(500);

    // App should remain stable (even if nothing happens)
    // Either still on main view or navigated somewhere valid
    const isMainView = await AppPage.voiceRecordingHeader.isDisplayed();
    const isSettings = await SettingsPage.settingsHeader.isDisplayed().catch(() => false);

    expect(isMainView || isSettings).toBe(true);
  });
});
