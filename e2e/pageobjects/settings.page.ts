/**
 * Page Object for the Settings page
 */
class SettingsPage {
  // ===== Header Elements =====

  /**
   * Settings page header
   */
  get settingsHeader() {
    return $('h2*=Settings');
  }

  /**
   * Settings description
   */
  get settingsDescription() {
    return $('p*=Configure your transcription preferences');
  }

  /**
   * Back button to return to main view
   */
  get backButton() {
    return $('button*=Back');
  }

  /**
   * Save Settings button
   */
  get saveButton() {
    return $('button*=Save Settings');
  }

  // ===== AI Enhancement Section =====

  /**
   * AI Enhancement section header
   */
  get aiEnhancementSection() {
    return $('div*=AI Enhancement');
  }

  /**
   * None AI provider option
   */
  get noneProviderOption() {
    return $('button*=None');
  }

  /**
   * OpenAI provider option
   */
  get openaiProviderOption() {
    return $('button*=OpenAI');
  }

  /**
   * Claude provider option
   */
  get claudeProviderOption() {
    return $('button*=Claude');
  }

  /**
   * OpenAI API key input (visible when OpenAI selected)
   */
  get openaiApiKeyInput() {
    return $('input[placeholder="sk-..."]');
  }

  /**
   * Anthropic API key input (visible when Claude selected)
   */
  get anthropicApiKeyInput() {
    return $('input[placeholder="sk-ant-..."]');
  }

  // ===== Transcription Model Section =====

  /**
   * Transcription Model section header
   */
  get transcriptionModelSection() {
    return $('div*=Transcription Model');
  }

  /**
   * Tiny model option
   */
  get tinyModelOption() {
    return $('button*=Tiny');
  }

  /**
   * Base model option
   */
  get baseModelOption() {
    return $('button*=Base');
  }

  /**
   * Small model option
   */
  get smallModelOption() {
    return $('button*=Small');
  }

  /**
   * Medium model option
   */
  get mediumModelOption() {
    return $('button*=Medium');
  }

  /**
   * Large model option
   */
  get largeModelOption() {
    return $('button*=Large');
  }

  // ===== Recording Options Section =====

  /**
   * Recording section header
   */
  get recordingSection() {
    return $('div*=Recording');
  }

  /**
   * Hold to record mode option
   */
  get holdToRecordOption() {
    return $('button*=Hold to record');
  }

  /**
   * Toggle on/off mode option
   */
  get toggleModeOption() {
    return $('button*=Toggle on/off');
  }

  /**
   * Auto-paste toggle
   */
  get autoPasteToggle() {
    return $('div*=Auto-paste');
  }

  // ===== Hotkey Section =====

  /**
   * Global Hotkey section header
   */
  get hotkeySection() {
    return $('div*=Global Hotkey');
  }

  /**
   * Cmd+Shift+Space hotkey preset
   */
  get cmdShiftSpacePreset() {
    return $('button*=⌘ + Shift + Space');
  }

  /**
   * F5 hotkey preset
   */
  get f5Preset() {
    return $('button*=F5');
  }

  // ===== Performance Section =====

  /**
   * Performance section header
   */
  get performanceSection() {
    return $('div*=Performance');
  }

  /**
   * Current backend indicator
   */
  get currentBackend() {
    return $('div*=Current Backend');
  }

  /**
   * Available accelerators section
   */
  get availableAccelerators() {
    return $('div*=Available Accelerators');
  }

  // ===== Accessibility Warning =====

  /**
   * Accessibility permission warning (shown when not granted)
   */
  get accessibilityWarning() {
    return $('div*=Accessibility Permission Required');
  }

  /**
   * Grant Permissions button
   */
  get grantPermissionsButton() {
    return $('button*=Grant Permissions');
  }

  // ===== Actions =====

  /**
   * Navigate to settings page
   */
  async open() {
    await this.settingsHeader.waitForDisplayed();
  }

  /**
   * Save the current settings
   */
  async saveSettings() {
    await this.saveButton.click();
  }

  /**
   * Go back to main view
   */
  async goBack() {
    await this.backButton.click();
  }

  /**
   * Select AI provider
   */
  async selectAiProvider(provider: 'none' | 'openai' | 'claude') {
    switch (provider) {
      case 'none':
        await this.noneProviderOption.click();
        break;
      case 'openai':
        await this.openaiProviderOption.click();
        break;
      case 'claude':
        await this.claudeProviderOption.click();
        break;
    }
  }

  /**
   * Select transcription model
   */
  async selectModel(model: 'tiny' | 'base' | 'small' | 'medium' | 'large') {
    switch (model) {
      case 'tiny':
        await this.tinyModelOption.click();
        break;
      case 'base':
        await this.baseModelOption.click();
        break;
      case 'small':
        await this.smallModelOption.click();
        break;
      case 'medium':
        await this.mediumModelOption.click();
        break;
      case 'large':
        await this.largeModelOption.click();
        break;
    }
  }

  /**
   * Select recording mode
   */
  async selectRecordingMode(mode: 'hold' | 'toggle') {
    switch (mode) {
      case 'hold':
        await this.holdToRecordOption.click();
        break;
      case 'toggle':
        await this.toggleModeOption.click();
        break;
    }
  }

  /**
   * Enter OpenAI API key
   */
  async enterOpenAiApiKey(key: string) {
    await this.openaiProviderOption.click();
    await this.openaiApiKeyInput.waitForDisplayed();
    await this.openaiApiKeyInput.setValue(key);
  }

  /**
   * Enter Anthropic API key
   */
  async enterAnthropicApiKey(key: string) {
    await this.claudeProviderOption.click();
    await this.anthropicApiKeyInput.waitForDisplayed();
    await this.anthropicApiKeyInput.setValue(key);
  }

  // ===== Assertions Helpers =====

  /**
   * Check if on settings page
   */
  async isOnSettingsPage(): Promise<boolean> {
    return await this.settingsHeader.isDisplayed();
  }

  /**
   * Check if accessibility warning is shown
   */
  async hasAccessibilityWarning(): Promise<boolean> {
    return await this.accessibilityWarning.isDisplayed();
  }

  /**
   * Get currently selected model
   */
  async getSelectedModel(): Promise<string | null> {
    const models = ['tiny', 'base', 'small', 'medium', 'large'];
    for (const model of models) {
      const btn = await $(`button*=${model.charAt(0).toUpperCase() + model.slice(1)}`);
      const classes = await btn.getAttribute('class');
      if (classes.includes('bg-orange') || classes.includes('border-orange')) {
        return model;
      }
    }
    return null;
  }
}

export default new SettingsPage();
