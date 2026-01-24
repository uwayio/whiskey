import { useState, useEffect, useCallback } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

interface SettingsData {
  openai_api_key: string;
  anthropic_api_key: string;
  ai_provider: "openai" | "anthropic" | "none";
  hotkey: string;
  recording_mode: "hold" | "toggle";
  whisper_model: "tiny" | "base" | "small" | "medium" | "large";
  auto_paste: boolean;
  language: "auto" | "en" | "zh";
  beam_size: number;
  coreml_enabled: boolean;
}

interface AccelerationInfo {
  platform: string;
  is_apple_silicon: boolean;
  macos_version: [number, number] | null;
  coreml_available: boolean;
  metal_available: boolean;
  cuda_available: boolean;
  ram_gb: number;
  recommended_backend: "coreml" | "metal" | "cuda" | "cpu";
  recommended_model: string;
}

interface ModelInfo {
  name: string;
  ggml_path: string | null;
  coreml_path: string | null;
  ggml_size_mb: number;
  coreml_size_mb: number;
  is_downloaded: boolean;
  has_coreml: boolean;
}

interface DownloadProgress {
  model: string;
  file_type: string;
  progress: number;
  downloaded_mb: number;
  total_mb: number;
}

interface TranscriptionInfo {
  backend: string;
  model: string;
  coreml_enabled: boolean;
}

interface CalibrationResult {
  completed_at: string;
  samples_used: number;
  best_settings: {
    noise_reduction_enabled: boolean;
    noise_reduction_strength: number;
    entropy_threshold: number;
  };
  baseline_wer: number;
  optimized_wer: number;
  improvement_percent: number;
  status: "pending" | "running" | "complete" | "failed";
}

interface CalibrationProgress {
  current_test: number;
  total_tests: number;
  current_sentence: number;
  total_sentences: number;
  percent: number;
  status: "pending" | "running" | "complete" | "failed";
}

interface Props {
  onBack: () => void;
}

// Common hotkey presets
const HOTKEY_PRESETS = [
  { label: "⌘ + Shift + Space", value: "CommandOrControl+Shift+Space" },
  { label: "⌘ + Shift + R", value: "CommandOrControl+Shift+R" },
  { label: "⌘ + Option + Space", value: "CommandOrControl+Alt+Space" },
  { label: "F5", value: "F5" },
];

// Convert internal hotkey format to display format
function formatHotkeyForDisplay(hotkey: string): string {
  return hotkey
    .replace("CommandOrControl", "⌘")
    .replace("Shift", "Shift")
    .replace("Alt", "Option")
    .replace("Control", "Ctrl")
    .replace(/\+/g, " + ");
}

export default function Settings({ onBack: _onBack }: Props) {
  const [settings, setSettings] = useState<SettingsData>({
    openai_api_key: "",
    anthropic_api_key: "",
    ai_provider: "none",
    hotkey: "CommandOrControl+Shift+Space",
    recording_mode: "hold",
    whisper_model: "base",
    auto_paste: true,
    language: "auto",
    beam_size: 5,
    coreml_enabled: false,
  });
  const [isSaving, setIsSaving] = useState(false);
  const [message, setMessage] = useState("");
  const [isDownloadingModel, setIsDownloadingModel] = useState(false);
  const [downloadProgress, setDownloadProgress] = useState<DownloadProgress | null>(null);
  const [hasAccessibilityPermission, setHasAccessibilityPermission] = useState(true);
  const [isRecordingHotkey, setIsRecordingHotkey] = useState(false);
  const [accelerationInfo, setAccelerationInfo] = useState<AccelerationInfo | null>(null);
  const [downloadedModels, setDownloadedModels] = useState<ModelInfo[]>([]);
  const [transcriptionInfo, setTranscriptionInfo] = useState<TranscriptionInfo | null>(null);
  const [calibrationResult, setCalibrationResult] = useState<CalibrationResult | null>(null);
  const [calibrationProgress, setCalibrationProgress] = useState<CalibrationProgress | null>(null);

  useEffect(() => {
    loadSettings();
    checkPermissions();
    loadAccelerationInfo();
    loadDownloadedModels();
    loadTranscriptionInfo();
    loadCalibrationResult();

    // Listen for download progress updates (legacy)
    const unlistenLegacy = listen<number>("download-progress", (event) => {
      setDownloadProgress({
        model: settings.whisper_model,
        file_type: "ggml",
        progress: event.payload,
        downloaded_mb: 0,
        total_mb: 0,
      });
    });

    // Listen for new model download progress updates
    const unlistenNew = listen<DownloadProgress>("model-download-progress", (event) => {
      setDownloadProgress(event.payload);
    });

    // Listen for calibration progress updates
    const unlistenProgress = listen<CalibrationProgress>("calibration-progress", (event) => {
      setCalibrationProgress(event.payload);
    });

    // Listen for calibration complete events
    const unlistenComplete = listen<CalibrationResult>("calibration-complete", (event) => {
      setCalibrationResult(event.payload);
      setCalibrationProgress(null);
    });

    return () => {
      unlistenLegacy.then((fn) => fn());
      unlistenNew.then((fn) => fn());
      unlistenProgress.then((fn) => fn());
      unlistenComplete.then((fn) => fn());
    };
  }, []);

  async function loadSettings() {
    try {
      const loaded = await invoke<SettingsData>("get_settings");
      setSettings(loaded);
    } catch (e) {
      console.error("Failed to load settings:", e);
    }
  }

  async function checkPermissions() {
    try {
      const hasPermission = await invoke<boolean>("check_accessibility_permission");
      setHasAccessibilityPermission(hasPermission);
    } catch (e) {
      console.error("Failed to check permissions:", e);
    }
  }

  async function loadAccelerationInfo() {
    try {
      const info = await invoke<AccelerationInfo>("detect_acceleration");
      setAccelerationInfo(info);
    } catch (e) {
      console.error("Failed to load acceleration info:", e);
    }
  }

  async function loadDownloadedModels() {
    try {
      const models = await invoke<ModelInfo[]>("get_downloaded_models");
      setDownloadedModels(models);
    } catch (e) {
      console.error("Failed to load downloaded models:", e);
    }
  }

  async function loadTranscriptionInfo() {
    try {
      const info = await invoke<TranscriptionInfo>("get_transcription_info");
      setTranscriptionInfo(info);
    } catch (e) {
      // Whisper might not be initialized yet
      console.log("Transcription info not available:", e);
    }
  }

  async function loadCalibrationResult() {
    try {
      const result = await invoke<CalibrationResult | null>("get_calibration_result");
      setCalibrationResult(result);
    } catch (e) {
      console.error("Failed to load calibration result:", e);
    }
  }

  async function requestPermissions() {
    try {
      await invoke("request_accessibility_permission");
      setMessage("Please grant accessibility permissions, then restart the app.");
      // Check again after a delay
      setTimeout(checkPermissions, 2000);
    } catch (e) {
      setMessage(`Failed to open permissions: ${e}`);
    }
  }

  async function saveSettings() {
    setIsSaving(true);
    setMessage("");
    try {
      await invoke("save_settings", { settings });
      // Update the hotkey registration
      await invoke("update_hotkey", { newHotkey: settings.hotkey });
      setMessage("Settings saved successfully!");
      setTimeout(() => setMessage(""), 3000);
    } catch (e) {
      setMessage(`Failed to save: ${e}`);
    } finally {
      setIsSaving(false);
    }
  }

  async function validateApiKey(provider: "openai" | "anthropic") {
    const key =
      provider === "openai"
        ? settings.openai_api_key
        : settings.anthropic_api_key;
    if (!key) {
      setMessage("Please enter an API key first");
      return;
    }
    try {
      const valid = await invoke<boolean>("validate_api_key", { provider, key });
      setMessage(valid ? "API key is valid!" : "API key is invalid");
      setTimeout(() => setMessage(""), 3000);
    } catch (e) {
      setMessage(`Validation failed: ${e}`);
    }
  }

  async function downloadModel(includeCoreml: boolean = false) {
    setIsDownloadingModel(true);
    setDownloadProgress(null);
    try {
      // Use the new acceleration-aware download if Core ML is requested
      if (includeCoreml && accelerationInfo?.coreml_available) {
        await invoke("download_model_with_acceleration", {
          model: settings.whisper_model,
          includeCoreml: true,
        });
        setMessage("Model downloaded with Core ML acceleration!");
      } else {
        await invoke("download_whisper_model", { model: settings.whisper_model });
        setMessage("Model downloaded successfully!");
      }
      // Refresh model list and transcription info
      await loadDownloadedModels();
      await loadTranscriptionInfo();
      setTimeout(() => setMessage(""), 3000);
    } catch (e) {
      setMessage(`Download failed: ${e}`);
    } finally {
      setIsDownloadingModel(false);
      setDownloadProgress(null);
    }
  }

  // Handle keyboard input for custom hotkey recording
  const handleKeyDown = useCallback((e: KeyboardEvent) => {
    if (!isRecordingHotkey) return;

    e.preventDefault();
    e.stopPropagation();

    const parts: string[] = [];

    // Build modifier string
    if (e.metaKey || e.ctrlKey) parts.push("CommandOrControl");
    if (e.shiftKey) parts.push("Shift");
    if (e.altKey) parts.push("Alt");

    // Get the key
    let key = e.key;
    if (key === " ") key = "Space";
    else if (key === "Enter") key = "Enter";
    else if (key === "Escape") {
      setIsRecordingHotkey(false);
      return;
    }
    else if (key.length === 1) key = key.toUpperCase();
    else if (key.startsWith("F") && key.length <= 3) key = key; // F1-F12

    // Only accept if we have at least one modifier or it's a function key
    if (parts.length > 0 || key.startsWith("F")) {
      if (!["Meta", "Control", "Shift", "Alt"].includes(key)) {
        parts.push(key);
        const newHotkey = parts.join("+");
        setSettings({ ...settings, hotkey: newHotkey });
        setIsRecordingHotkey(false);
      }
    }
  }, [isRecordingHotkey, settings]);

  useEffect(() => {
    if (isRecordingHotkey) {
      window.addEventListener("keydown", handleKeyDown);
      return () => window.removeEventListener("keydown", handleKeyDown);
    }
  }, [isRecordingHotkey, handleKeyDown]);

  return (
    <div className="max-w-2xl mx-auto">
      <div className="mb-6">
        <h1 className="text-2xl font-semibold text-gray-900">Settings</h1>
        <p className="text-gray-500 mt-1">Configure your transcription preferences</p>
      </div>

      <div className="space-y-6">
        {/* Permissions Warning */}
        {!hasAccessibilityPermission && (
          <div className="bg-yellow-50 border border-yellow-200 rounded-2xl p-4">
            <div className="flex items-start gap-3">
              <svg className="w-5 h-5 text-yellow-600 mt-0.5 flex-shrink-0" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 9v2m0 4h.01m-6.938 4h13.856c1.54 0 2.502-1.667 1.732-3L13.732 4c-.77-1.333-2.694-1.333-3.464 0L3.34 16c-.77 1.333.192 3 1.732 3z" />
              </svg>
              <div className="flex-1">
                <h3 className="font-medium text-yellow-800">Accessibility Permission Required</h3>
                <p className="text-sm text-yellow-700 mt-1">
                  Whiskey needs accessibility permissions to use global hotkeys and auto-paste.
                </p>
                <button
                  onClick={requestPermissions}
                  className="mt-3 px-4 py-2 bg-yellow-600 text-white rounded-lg text-sm font-medium hover:bg-yellow-700 transition-colors"
                >
                  Grant Permissions
                </button>
              </div>
            </div>
          </div>
        )}

        {/* AI Enhancement Section */}
        <div className="bg-white rounded-2xl p-6 shadow-sm">
          <h2 className="text-lg font-semibold text-gray-900 mb-4">AI Enhancement</h2>
          <p className="text-sm text-gray-500 mb-4">
            Use AI to clean up transcriptions by removing filler words and improving punctuation.
          </p>

          <div className="space-y-4">
            <div>
              <label className="block text-sm font-medium text-gray-700 mb-2">
                Provider
              </label>
              <div className="grid grid-cols-3 gap-2">
                {[
                  { id: "none", label: "None" },
                  { id: "openai", label: "OpenAI" },
                  { id: "anthropic", label: "Claude" },
                ].map((provider) => (
                  <button
                    key={provider.id}
                    onClick={() =>
                      setSettings({
                        ...settings,
                        ai_provider: provider.id as SettingsData["ai_provider"],
                      })
                    }
                    className={`px-4 py-2.5 rounded-xl text-sm font-medium transition-colors ${
                      settings.ai_provider === provider.id
                        ? "bg-orange-500 text-white"
                        : "bg-gray-100 text-gray-700 hover:bg-gray-200"
                    }`}
                  >
                    {provider.label}
                  </button>
                ))}
              </div>
            </div>

            {settings.ai_provider === "openai" && (
              <div>
                <div className="flex items-center justify-between mb-2">
                  <label className="text-sm font-medium text-gray-700">
                    OpenAI API Key
                  </label>
                  <a
                    href="https://platform.openai.com/api-keys"
                    target="_blank"
                    rel="noopener noreferrer"
                    className="text-xs text-orange-500 hover:text-orange-600 flex items-center gap-1"
                  >
                    Get your key
                    <svg className="w-3 h-3" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                      <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M10 6H6a2 2 0 00-2 2v10a2 2 0 002 2h10a2 2 0 002-2v-4M14 4h6m0 0v6m0-6L10 14" />
                    </svg>
                  </a>
                </div>
                <div className="flex gap-2">
                  <input
                    type="password"
                    value={settings.openai_api_key}
                    onChange={(e) =>
                      setSettings({
                        ...settings,
                        openai_api_key: e.target.value,
                      })
                    }
                    placeholder="sk-..."
                    className="flex-1 px-4 py-2.5 border border-gray-200 rounded-xl bg-gray-50 focus:bg-white focus:border-orange-300 focus:ring-2 focus:ring-orange-100 outline-none transition-all"
                  />
                  <button
                    onClick={() => validateApiKey("openai")}
                    className="px-4 py-2.5 bg-gray-100 text-gray-700 rounded-xl hover:bg-gray-200 font-medium transition-colors"
                  >
                    Validate
                  </button>
                </div>
                <p className="mt-2 text-xs text-gray-400 flex items-center gap-1">
                  <svg className="w-3 h-3" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 15v2m-6 4h12a2 2 0 002-2v-6a2 2 0 00-2-2H6a2 2 0 00-2 2v6a2 2 0 002 2zm10-10V7a4 4 0 00-8 0v4h8z" />
                  </svg>
                  Stored locally, never sent to our servers
                </p>
              </div>
            )}

            {settings.ai_provider === "anthropic" && (
              <div>
                <div className="flex items-center justify-between mb-2">
                  <label className="text-sm font-medium text-gray-700">
                    Anthropic API Key
                  </label>
                  <a
                    href="https://console.anthropic.com/settings/keys"
                    target="_blank"
                    rel="noopener noreferrer"
                    className="text-xs text-orange-500 hover:text-orange-600 flex items-center gap-1"
                  >
                    Get your key
                    <svg className="w-3 h-3" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                      <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M10 6H6a2 2 0 00-2 2v10a2 2 0 002 2h10a2 2 0 002-2v-4M14 4h6m0 0v6m0-6L10 14" />
                    </svg>
                  </a>
                </div>
                <div className="flex gap-2">
                  <input
                    type="password"
                    value={settings.anthropic_api_key}
                    onChange={(e) =>
                      setSettings({
                        ...settings,
                        anthropic_api_key: e.target.value,
                      })
                    }
                    placeholder="sk-ant-..."
                    className="flex-1 px-4 py-2.5 border border-gray-200 rounded-xl bg-gray-50 focus:bg-white focus:border-orange-300 focus:ring-2 focus:ring-orange-100 outline-none transition-all"
                  />
                  <button
                    onClick={() => validateApiKey("anthropic")}
                    className="px-4 py-2.5 bg-gray-100 text-gray-700 rounded-xl hover:bg-gray-200 font-medium transition-colors"
                  >
                    Validate
                  </button>
                </div>
                <p className="mt-2 text-xs text-gray-400 flex items-center gap-1">
                  <svg className="w-3 h-3" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 15v2m-6 4h12a2 2 0 002-2v-6a2 2 0 00-2-2H6a2 2 0 00-2 2v6a2 2 0 002 2zm10-10V7a4 4 0 00-8 0v4h8z" />
                  </svg>
                  Stored locally, never sent to our servers
                </p>
              </div>
            )}
          </div>
        </div>

        {/* Whisper Model Section */}
        <div className="bg-white rounded-2xl p-6 shadow-sm">
          <h2 className="text-lg font-semibold text-gray-900 mb-4">Transcription Model</h2>
          <p className="text-sm text-gray-500 mb-4">
            Select the Whisper model for local transcription. Larger models are more accurate but slower.
          </p>

          <div className="space-y-4">
            <div className="grid grid-cols-3 gap-3">
              {[
                { id: "tiny", name: "Tiny", size: "75 MB", speed: "Fastest", accuracy: "Basic" },
                { id: "base", name: "Base", size: "142 MB", speed: "Fast", accuracy: "Good" },
                { id: "small", name: "Small", size: "466 MB", speed: "Medium", accuracy: "Better" },
              ].map((model) => (
                <button
                  key={model.id}
                  onClick={() =>
                    setSettings({
                      ...settings,
                      whisper_model: model.id as SettingsData["whisper_model"],
                    })
                  }
                  className={`p-4 rounded-xl text-left transition-all ${
                    settings.whisper_model === model.id
                      ? "bg-orange-50 border-2 border-orange-500"
                      : "bg-gray-50 border-2 border-transparent hover:bg-gray-100"
                  }`}
                >
                  <div className="font-semibold text-gray-900">{model.name}</div>
                  <div className="text-xs text-gray-500 mt-1">{model.size}</div>
                  <div className="text-xs text-gray-400">{model.accuracy}</div>
                </button>
              ))}
            </div>
            <div className="grid grid-cols-2 gap-3">
              {[
                { id: "medium", name: "Medium", size: "1.5 GB", speed: "Slower", accuracy: "Very Good", recommended: false },
                { id: "large", name: "Large v3", size: "3 GB", speed: "Slowest", accuracy: "Best", recommended: true },
              ].map((model) => (
                <button
                  key={model.id}
                  onClick={() =>
                    setSettings({
                      ...settings,
                      whisper_model: model.id as SettingsData["whisper_model"],
                    })
                  }
                  className={`p-4 rounded-xl text-left transition-all ${
                    settings.whisper_model === model.id
                      ? "bg-orange-50 border-2 border-orange-500"
                      : "bg-gray-50 border-2 border-transparent hover:bg-gray-100"
                  }`}
                >
                  <div className="flex items-center gap-2">
                    <span className="font-semibold text-gray-900">{model.name}</span>
                    {model.recommended && (
                      <span className="px-1.5 py-0.5 bg-green-100 text-green-700 text-xs rounded-full">Best</span>
                    )}
                  </div>
                  <div className="text-xs text-gray-500 mt-1">{model.size}</div>
                  <div className="text-xs text-gray-400">{model.accuracy} accuracy</div>
                </button>
              ))}
            </div>

            {/* Download buttons */}
            <div className="space-y-2">
              {accelerationInfo?.coreml_available ? (
                <>
                  <button
                    onClick={() => downloadModel(true)}
                    disabled={isDownloadingModel}
                    className="w-full px-4 py-3 bg-orange-500 text-white rounded-xl font-medium hover:bg-orange-600 disabled:opacity-50 transition-colors"
                  >
                    {isDownloadingModel && downloadProgress
                      ? `Downloading ${downloadProgress.file_type === 'coreml' ? 'Core ML' : 'Model'}... ${downloadProgress.progress}%`
                      : "Download with Core ML (Recommended)"}
                  </button>
                  <button
                    onClick={() => downloadModel(false)}
                    disabled={isDownloadingModel}
                    className="w-full px-4 py-2 bg-gray-100 text-gray-700 rounded-xl font-medium hover:bg-gray-200 disabled:opacity-50 transition-colors text-sm"
                  >
                    Download CPU-only version
                  </button>
                </>
              ) : (
                <button
                  onClick={() => downloadModel(false)}
                  disabled={isDownloadingModel}
                  className="w-full px-4 py-3 bg-orange-500 text-white rounded-xl font-medium hover:bg-orange-600 disabled:opacity-50 transition-colors"
                >
                  {isDownloadingModel && downloadProgress
                    ? `Downloading... ${downloadProgress.progress}%`
                    : "Download Model"}
                </button>
              )}

              {/* Show model status */}
              {(() => {
                const currentModel = downloadedModels.find(m => m.name === settings.whisper_model);
                if (currentModel?.is_downloaded) {
                  return (
                    <div className="flex items-center gap-2 text-sm text-green-600 mt-2">
                      <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                        <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M5 13l4 4L19 7" />
                      </svg>
                      <span>
                        Model downloaded
                        {currentModel.has_coreml && " with Core ML acceleration"}
                      </span>
                    </div>
                  );
                }
                return null;
              })()}
            </div>

            {/* Language Selection */}
            <div className="pt-2">
              <label className="block text-sm font-medium text-gray-700 mb-2">
                Language
              </label>
              <div className="grid grid-cols-3 gap-2">
                {[
                  { id: "auto", name: "Auto-detect", flag: "🌐" },
                  { id: "en", name: "English", flag: "🇺🇸" },
                  { id: "zh", name: "中文", flag: "🇨🇳" },
                ].map((lang) => (
                  <button
                    key={lang.id}
                    onClick={() =>
                      setSettings({
                        ...settings,
                        language: lang.id as SettingsData["language"],
                      })
                    }
                    className={`px-4 py-2.5 rounded-xl text-sm font-medium transition-colors ${
                      settings.language === lang.id
                        ? "bg-orange-500 text-white"
                        : "bg-gray-100 text-gray-700 hover:bg-gray-200"
                    }`}
                  >
                    <span className="mr-1">{lang.flag}</span> {lang.name}
                  </button>
                ))}
              </div>
              <p className="mt-2 text-xs text-gray-500">
                Auto-detect works well for mixed language content
              </p>
            </div>

            {/* Beam Size Selection */}
            <div className="pt-2">
              <label className="block text-sm font-medium text-gray-700 mb-2">
                Accuracy (Beam Size)
              </label>
              <div className="grid grid-cols-4 gap-2">
                {[
                  { value: 1, label: "Fast", desc: "Quick, lower accuracy" },
                  { value: 3, label: "Balanced", desc: "Good balance" },
                  { value: 5, label: "Accurate", desc: "Better accuracy" },
                  { value: 8, label: "Best", desc: "Highest accuracy" },
                ].map((option) => (
                  <button
                    key={option.value}
                    onClick={() =>
                      setSettings({
                        ...settings,
                        beam_size: option.value,
                      })
                    }
                    className={`p-2 rounded-xl text-center transition-all ${
                      settings.beam_size === option.value
                        ? "bg-orange-50 border-2 border-orange-500"
                        : "bg-gray-50 border-2 border-transparent hover:bg-gray-100"
                    }`}
                  >
                    <div className="font-medium text-sm text-gray-900">{option.label}</div>
                    <div className="text-xs text-gray-500">{option.value}</div>
                  </button>
                ))}
              </div>
              <p className="mt-2 text-xs text-gray-500">
                Higher values improve accuracy but increase processing time
              </p>
            </div>
          </div>
        </div>

        {/* Performance Section */}
        {accelerationInfo && (
          <div className="bg-white rounded-2xl p-6 shadow-sm">
            <h2 className="text-lg font-semibold text-gray-900 mb-4">Performance</h2>
            <p className="text-sm text-gray-500 mb-4">
              Hardware acceleration status for faster transcription.
            </p>

            <div className="space-y-4">
              {/* Current Backend Status */}
              <div className="bg-gray-50 rounded-xl p-4">
                <div className="flex items-center justify-between">
                  <div>
                    <div className="font-medium text-gray-900">Current Backend</div>
                    <div className="text-sm text-gray-500 mt-1">
                      {transcriptionInfo ? (
                        <span className="flex items-center gap-2">
                          {transcriptionInfo.backend === "CoreML" && (
                            <span className="inline-flex items-center gap-1 text-green-600">
                              <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M13 10V3L4 14h7v7l9-11h-7z" />
                              </svg>
                              Core ML (Neural Engine) - ~6x faster
                            </span>
                          )}
                          {transcriptionInfo.backend === "Metal" && (
                            <span className="inline-flex items-center gap-1 text-blue-600">
                              <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 3v2m6-2v2M9 19v2m6-2v2M5 9H3m2 6H3m18-6h-2m2 6h-2M7 19h10a2 2 0 002-2V7a2 2 0 00-2-2H7a2 2 0 00-2 2v10a2 2 0 002 2z" />
                              </svg>
                              Metal (GPU) - ~3x faster
                            </span>
                          )}
                          {transcriptionInfo.backend === "Cuda" && (
                            <span className="inline-flex items-center gap-1 text-green-600">
                              <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 3v2m6-2v2M9 19v2m6-2v2M5 9H3m2 6H3m18-6h-2m2 6h-2M7 19h10a2 2 0 002-2V7a2 2 0 00-2-2H7a2 2 0 00-2 2v10a2 2 0 002 2z" />
                              </svg>
                              CUDA (NVIDIA GPU) - ~4x faster
                            </span>
                          )}
                          {transcriptionInfo.backend === "Cpu" && (
                            <span className="text-gray-600">CPU - Baseline speed</span>
                          )}
                        </span>
                      ) : (
                        <span className="text-gray-400">No model loaded</span>
                      )}
                    </div>
                  </div>
                </div>
              </div>

              {/* System Info */}
              <div className="grid grid-cols-2 gap-3">
                <div className="bg-gray-50 rounded-xl p-3">
                  <div className="text-xs text-gray-500">Platform</div>
                  <div className="font-medium text-gray-900 mt-1">
                    {accelerationInfo.is_apple_silicon ? "Apple Silicon" : accelerationInfo.platform}
                  </div>
                </div>
                <div className="bg-gray-50 rounded-xl p-3">
                  <div className="text-xs text-gray-500">RAM</div>
                  <div className="font-medium text-gray-900 mt-1">{accelerationInfo.ram_gb} GB</div>
                </div>
              </div>

              {/* Available Accelerators */}
              <div>
                <div className="text-sm font-medium text-gray-700 mb-2">Available Accelerators</div>
                <div className="flex flex-wrap gap-2">
                  {accelerationInfo.coreml_available && (
                    <span className="px-3 py-1 bg-green-100 text-green-700 rounded-full text-sm">
                      Core ML (ANE)
                    </span>
                  )}
                  {accelerationInfo.metal_available && (
                    <span className="px-3 py-1 bg-blue-100 text-blue-700 rounded-full text-sm">
                      Metal (GPU)
                    </span>
                  )}
                  {accelerationInfo.cuda_available && (
                    <span className="px-3 py-1 bg-green-100 text-green-700 rounded-full text-sm">
                      CUDA (NVIDIA)
                    </span>
                  )}
                  <span className="px-3 py-1 bg-gray-100 text-gray-600 rounded-full text-sm">
                    CPU
                  </span>
                </div>
              </div>

              {/* Recommended Model */}
              <div className="pt-2 border-t border-gray-100">
                <div className="text-sm text-gray-500">
                  Recommended model for your system:{" "}
                  <span className="font-medium text-gray-900">{accelerationInfo.recommended_model}</span>
                </div>
              </div>
            </div>
          </div>
        )}

        {/* Voice Calibration Section */}
        <div className="bg-white rounded-2xl p-6 shadow-sm">
          <h2 className="text-lg font-semibold text-gray-900 mb-4">Voice Calibration</h2>
          <p className="text-sm text-gray-500 mb-4">
            Optimize transcription settings for your voice and environment.
          </p>

          {calibrationProgress?.status === "running" ? (
            <div className="bg-orange-50 rounded-xl p-4">
              <div className="flex items-center gap-3 mb-3">
                <svg className="animate-spin h-5 w-5 text-orange-500" viewBox="0 0 24 24">
                  <circle className="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" strokeWidth="4" fill="none" />
                  <path className="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4z" />
                </svg>
                <span className="font-medium text-orange-700">
                  Optimizing... {Math.round(calibrationProgress.percent)}%
                </span>
              </div>
              <div className="w-full bg-orange-200 rounded-full h-2">
                <div
                  className="bg-orange-500 h-2 rounded-full transition-all"
                  style={{ width: `${calibrationProgress.percent}%` }}
                />
              </div>
              <p className="text-sm text-orange-600 mt-2">
                Testing configuration {calibrationProgress.current_test}/{calibrationProgress.total_tests}
              </p>
            </div>
          ) : calibrationResult?.status === "complete" ? (
            <div className="bg-green-50 rounded-xl p-4">
              <div className="flex items-center gap-2 text-green-700 mb-2">
                <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M5 13l4 4L19 7" />
                </svg>
                <span className="font-medium">Optimized for your voice</span>
              </div>
              {calibrationResult.improvement_percent > 0 && (
                <p className="text-sm text-green-600">
                  {calibrationResult.improvement_percent.toFixed(1)}% accuracy improvement detected
                </p>
              )}
              <p className="text-xs text-green-500 mt-1">
                Calibrated {new Date(calibrationResult.completed_at).toLocaleDateString()}
              </p>
            </div>
          ) : (
            <div className="bg-gray-50 rounded-xl p-4">
              <p className="text-sm text-gray-600 mb-3">
                No calibration data yet. Complete the tutorial to calibrate.
              </p>
            </div>
          )}

          <button
            onClick={() => {/* TODO: Open recalibration modal */}}
            className="mt-4 w-full px-4 py-2 bg-gray-100 text-gray-700 rounded-xl font-medium hover:bg-gray-200 transition-colors"
          >
            Re-calibrate
          </button>
        </div>

        {/* Recording Options Section */}
        <div className="bg-white rounded-2xl p-6 shadow-sm">
          <h2 className="text-lg font-semibold text-gray-900 mb-4">Recording</h2>

          <div className="space-y-4">
            <div>
              <label className="block text-sm font-medium text-gray-700 mb-2">
                Recording Mode
              </label>
              <div className="grid grid-cols-2 gap-2">
                {[
                  { id: "hold", label: "Hold to record" },
                  { id: "toggle", label: "Toggle on/off" },
                ].map((mode) => (
                  <button
                    key={mode.id}
                    onClick={() =>
                      setSettings({
                        ...settings,
                        recording_mode: mode.id as "hold" | "toggle",
                      })
                    }
                    className={`px-4 py-2.5 rounded-xl text-sm font-medium transition-colors ${
                      settings.recording_mode === mode.id
                        ? "bg-orange-500 text-white"
                        : "bg-gray-100 text-gray-700 hover:bg-gray-200"
                    }`}
                  >
                    {mode.label}
                  </button>
                ))}
              </div>
            </div>

            <div className="flex items-center justify-between py-3">
              <div>
                <div className="font-medium text-gray-900">Auto-paste</div>
                <div className="text-sm text-gray-500">
                  Automatically paste after transcription
                </div>
              </div>
              <button
                onClick={() =>
                  setSettings({ ...settings, auto_paste: !settings.auto_paste })
                }
                className={`relative w-12 h-7 rounded-full transition-colors ${
                  settings.auto_paste ? "bg-orange-500" : "bg-gray-200"
                }`}
              >
                <span
                  className={`absolute top-1 w-5 h-5 bg-white rounded-full shadow transition-transform ${
                    settings.auto_paste ? "left-6" : "left-1"
                  }`}
                />
              </button>
            </div>

            <div className="pt-2">
              <label className="block text-sm font-medium text-gray-700 mb-2">
                Global Hotkey
              </label>

              {/* Preset buttons */}
              <div className="grid grid-cols-2 gap-2 mb-3">
                {HOTKEY_PRESETS.map((preset) => (
                  <button
                    key={preset.value}
                    onClick={() => setSettings({ ...settings, hotkey: preset.value })}
                    className={`px-3 py-2 rounded-lg text-sm font-medium transition-colors ${
                      settings.hotkey === preset.value
                        ? "bg-orange-500 text-white"
                        : "bg-gray-100 text-gray-700 hover:bg-gray-200"
                    }`}
                  >
                    {preset.label}
                  </button>
                ))}
              </div>

              {/* Custom hotkey input */}
              <div
                onClick={() => setIsRecordingHotkey(true)}
                className={`px-4 py-3 rounded-xl font-mono text-sm cursor-pointer transition-all ${
                  isRecordingHotkey
                    ? "bg-orange-50 border-2 border-orange-500 text-orange-700"
                    : "bg-gray-50 border-2 border-transparent text-gray-700 hover:bg-gray-100"
                }`}
              >
                {isRecordingHotkey ? (
                  <span className="animate-pulse">Press your hotkey combination...</span>
                ) : (
                  <span>{formatHotkeyForDisplay(settings.hotkey)}</span>
                )}
              </div>

              <p className="mt-2 text-xs text-gray-500">
                {isRecordingHotkey
                  ? "Press Escape to cancel"
                  : "Click to set a custom hotkey, or select a preset above"}
              </p>

              {!hasAccessibilityPermission && (
                <p className="mt-2 text-xs text-yellow-600 flex items-center gap-1">
                  <svg className="w-3 h-3" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 9v2m0 4h.01" />
                  </svg>
                  Accessibility permission required for global hotkeys
                </p>
              )}
            </div>
          </div>
        </div>

        {/* Message Toast */}
        {message && (
          <div
            className={`fixed bottom-6 left-1/2 -translate-x-1/2 px-6 py-3 rounded-xl shadow-lg ${
              message.includes("success") || message.includes("valid!")
                ? "bg-green-500 text-white"
                : message.includes("fail") || message.includes("invalid")
                ? "bg-red-500 text-white"
                : "bg-gray-800 text-white"
            }`}
          >
            {message}
          </div>
        )}

        {/* Save Button */}
        <button
          onClick={saveSettings}
          disabled={isSaving}
          className="w-full px-4 py-3 bg-gray-900 text-white rounded-xl font-medium hover:bg-gray-800 disabled:opacity-50 transition-colors"
        >
          {isSaving ? "Saving..." : "Save Settings"}
        </button>
      </div>
    </div>
  );
}
