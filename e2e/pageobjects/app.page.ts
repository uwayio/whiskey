/**
 * Page Object for the main Whiskey application
 */
class AppPage {
  // ===== Main View Elements =====

  /**
   * The main record button
   */
  get recordButton() {
    return $('[data-tutorial="record-button"]');
  }

  /**
   * Voice Recording header
   */
  get voiceRecordingHeader() {
    return $('h1*=Voice Recording');
  }

  /**
   * Stats section - Recordings count
   */
  get recordingsStatCard() {
    return $('div*=Recordings');
  }

  /**
   * Stats section - Total Time
   */
  get totalTimeStatCard() {
    return $('div*=Total Time');
  }

  /**
   * Stats section - Words count
   */
  get wordsStatCard() {
    return $('div*=Words');
  }

  /**
   * Stats section - Speed (WPM)
   */
  get speedStatCard() {
    return $('div*=Speed');
  }

  /**
   * Test Transcription button (debug mode)
   */
  get testTranscriptionButton() {
    return $('button*=Test Transcription');
  }

  // ===== Navigation Elements =====

  /**
   * Settings button in sidebar
   */
  get settingsButton() {
    return $('[title="Settings"]');
  }

  /**
   * History button in sidebar
   */
  get historyButton() {
    return $('div*=History');
  }

  /**
   * Home/main view button in sidebar
   */
  get homeButton() {
    return $('[title="Home"]');
  }

  // ===== Quick Tips Section =====

  /**
   * Prompt Mode tip card
   */
  get promptModeTip() {
    return $('div*=Prompt Mode');
  }

  /**
   * AI Enhancement tip card
   */
  get aiEnhancementTip() {
    return $('div*=AI Enhancement');
  }

  /**
   * Auto-Paste tip card
   */
  get autoPasteTip() {
    return $('div*=Auto-Paste');
  }

  // ===== Actions =====

  /**
   * Navigate to the main view
   */
  async open() {
    // In Tauri E2E, the app is already opened by the driver
    await this.voiceRecordingHeader.waitForDisplayed();
  }

  /**
   * Start recording by pressing the record button
   */
  async startRecording() {
    await this.recordButton.click();
  }

  /**
   * Stop recording by releasing the record button
   * Note: In E2E, we simulate mouse up on the button
   */
  async stopRecording() {
    // For hold-to-record mode, we need to release
    await browser.releaseActions();
  }

  /**
   * Navigate to Settings
   */
  async goToSettings() {
    await this.settingsButton.click();
  }

  /**
   * Navigate to History
   */
  async goToHistory() {
    await this.historyButton.click();
  }

  /**
   * Run the test transcription
   */
  async runTestTranscription() {
    await this.testTranscriptionButton.click();
  }

  // ===== Assertions Helpers =====

  /**
   * Check if the app is on the main view
   */
  async isOnMainView(): Promise<boolean> {
    return await this.voiceRecordingHeader.isDisplayed();
  }

  /**
   * Get the recordings count from stats
   */
  async getRecordingsCount(): Promise<string> {
    const card = await this.recordingsStatCard;
    const text = await card.$('.text-2xl').getText();
    return text;
  }

  /**
   * Check if recording is active (button has recording class)
   */
  async isRecording(): Promise<boolean> {
    const button = await this.recordButton;
    const classes = await button.getAttribute('class');
    return classes.includes('animate-pulse') || classes.includes('bg-red');
  }
}

export default new AppPage();
