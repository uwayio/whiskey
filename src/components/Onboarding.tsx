import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

interface Props {
  onComplete: () => void;
}

type Step = "welcome" | "model" | "api" | "complete";

export default function Onboarding({ onComplete }: Props) {
  const [step, setStep] = useState<Step>("welcome");
  const [selectedModel, setSelectedModel] = useState<"tiny" | "base" | "small">("base");
  const [isDownloading, setIsDownloading] = useState(false);
  const [downloadProgress, setDownloadProgress] = useState(0);
  const [aiProvider, setAiProvider] = useState<"openai" | "anthropic" | "none">("none");
  const [apiKey, setApiKey] = useState("");
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    const unlisten = listen<number>("download-progress", (event) => {
      setDownloadProgress(event.payload);
    });
    return () => {
      unlisten.then((fn) => fn());
    };
  }, []);

  async function downloadModel() {
    setIsDownloading(true);
    setDownloadProgress(0);
    setError(null);
    try {
      await invoke("download_whisper_model", { model: selectedModel });
      setStep("api");
    } catch (e) {
      console.error("Download failed:", e);
      setError(`Download failed: ${e}`);
    } finally {
      setIsDownloading(false);
    }
  }

  async function completeSetup() {
    try {
      const settings = {
        openai_api_key: aiProvider === "openai" ? apiKey : "",
        anthropic_api_key: aiProvider === "anthropic" ? apiKey : "",
        ai_provider: aiProvider,
        hotkey: "CommandOrControl+Shift+Space",
        recording_mode: "hold",
        whisper_model: selectedModel,
        auto_paste: true,
      };
      await invoke("save_settings", { settings });
      setStep("complete");
    } catch (e) {
      console.error("Failed to save settings:", e);
    }
  }

  if (step === "welcome") {
    return (
      <div className="min-h-screen bg-gray-50 flex items-center justify-center p-6">
        <div className="max-w-md w-full">
          <div className="bg-white rounded-3xl p-10 shadow-sm text-center">
            <div className="w-20 h-20 mx-auto mb-6 bg-gradient-to-br from-orange-400 to-orange-500 rounded-2xl flex items-center justify-center shadow-lg shadow-orange-500/20">
              <svg className="w-10 h-10 text-white" fill="currentColor" viewBox="0 0 24 24">
                <path d="M12 14c1.66 0 3-1.34 3-3V5c0-1.66-1.34-3-3-3S9 3.34 9 5v6c0 1.66 1.34 3 3 3z" />
                <path d="M17 11c0 2.76-2.24 5-5 5s-5-2.24-5-5H5c0 3.53 2.61 6.43 6 6.92V21h2v-3.08c3.39-.49 6-3.39 6-6.92h-2z" />
              </svg>
            </div>
            <h1 className="text-2xl font-bold text-gray-900 mb-2">
              Welcome to Whiskey
            </h1>
            <p className="text-gray-500 mb-8">
              Voice-to-text transcription with local AI processing and optional cloud enhancement.
            </p>
            <button
              onClick={() => setStep("model")}
              className="w-full px-6 py-3.5 bg-gray-900 text-white rounded-xl font-semibold hover:bg-gray-800 transition-colors"
            >
              Get Started
            </button>
          </div>
        </div>
      </div>
    );
  }

  if (step === "model") {
    return (
      <div className="min-h-screen bg-gray-50 flex items-center justify-center p-6">
        <div className="max-w-md w-full">
          <div className="bg-white rounded-3xl p-8 shadow-sm">
            <div className="text-center mb-6">
              <div className="inline-flex items-center gap-2 px-3 py-1 bg-orange-100 text-orange-600 rounded-full text-sm font-medium mb-4">
                Step 1 of 2
              </div>
              <h2 className="text-xl font-bold text-gray-900 mb-2">
                Choose a Model
              </h2>
              <p className="text-gray-500 text-sm">
                Select a Whisper model for local transcription
              </p>
            </div>

            <div className="space-y-3 mb-6">
              {[
                { id: "tiny", name: "Tiny", size: "75MB", desc: "Fastest, basic accuracy" },
                { id: "base", name: "Base", size: "142MB", desc: "Balanced speed & accuracy" },
                { id: "small", name: "Small", size: "466MB", desc: "Best accuracy, slower" },
              ].map((model) => (
                <button
                  key={model.id}
                  onClick={() => setSelectedModel(model.id as typeof selectedModel)}
                  className={`w-full p-4 rounded-xl text-left transition-all ${
                    selectedModel === model.id
                      ? "bg-orange-50 border-2 border-orange-500"
                      : "bg-gray-50 border-2 border-transparent hover:bg-gray-100"
                  }`}
                >
                  <div className="flex justify-between items-center">
                    <span className="font-semibold text-gray-900">{model.name}</span>
                    <span className="text-sm text-gray-500">{model.size}</span>
                  </div>
                  <p className="text-sm text-gray-500 mt-1">{model.desc}</p>
                </button>
              ))}
            </div>

            {error && (
              <div className="mb-4 p-3 bg-red-50 border border-red-200 rounded-xl text-red-600 text-sm">
                {error}
              </div>
            )}

            <button
              onClick={downloadModel}
              disabled={isDownloading}
              className="w-full px-6 py-3.5 bg-orange-500 text-white rounded-xl font-semibold hover:bg-orange-600 disabled:opacity-50 transition-colors"
            >
              {isDownloading ? (
                <span className="flex items-center justify-center gap-2">
                  <svg className="animate-spin h-5 w-5" viewBox="0 0 24 24">
                    <circle className="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" strokeWidth="4" fill="none" />
                    <path className="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z" />
                  </svg>
                  Downloading... {downloadProgress}%
                </span>
              ) : (
                "Download & Continue"
              )}
            </button>
          </div>
        </div>
      </div>
    );
  }

  if (step === "api") {
    return (
      <div className="min-h-screen bg-gray-50 flex items-center justify-center p-6">
        <div className="max-w-md w-full">
          <div className="bg-white rounded-3xl p-8 shadow-sm">
            <div className="text-center mb-6">
              <div className="inline-flex items-center gap-2 px-3 py-1 bg-orange-100 text-orange-600 rounded-full text-sm font-medium mb-4">
                Step 2 of 2 · Optional
              </div>
              <h2 className="text-xl font-bold text-gray-900 mb-2">
                AI Enhancement
              </h2>
              <p className="text-gray-500 text-sm">
                Add an API key for AI-powered cleanup
              </p>
            </div>

            <div className="space-y-3 mb-6">
              {[
                { id: "none", name: "None", desc: "Use raw transcription only" },
                { id: "openai", name: "OpenAI", desc: "GPT-4 for text enhancement" },
                { id: "anthropic", name: "Claude", desc: "Claude for text enhancement" },
              ].map((provider) => (
                <button
                  key={provider.id}
                  onClick={() => setAiProvider(provider.id as typeof aiProvider)}
                  className={`w-full p-4 rounded-xl text-left transition-all ${
                    aiProvider === provider.id
                      ? "bg-orange-50 border-2 border-orange-500"
                      : "bg-gray-50 border-2 border-transparent hover:bg-gray-100"
                  }`}
                >
                  <span className="font-semibold text-gray-900">{provider.name}</span>
                  <p className="text-sm text-gray-500 mt-1">{provider.desc}</p>
                </button>
              ))}
            </div>

            {aiProvider !== "none" && (
              <div className="mb-6">
                <div className="flex items-center justify-between mb-2">
                  <label className="text-sm font-medium text-gray-700">
                    API Key
                  </label>
                  <a
                    href={aiProvider === "openai"
                      ? "https://platform.openai.com/api-keys"
                      : "https://console.anthropic.com/settings/keys"}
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
                <input
                  type="password"
                  value={apiKey}
                  onChange={(e) => setApiKey(e.target.value)}
                  placeholder={aiProvider === "openai" ? "sk-..." : "sk-ant-..."}
                  className="w-full px-4 py-3 border border-gray-200 rounded-xl bg-gray-50 focus:bg-white focus:border-orange-300 focus:ring-2 focus:ring-orange-100 outline-none transition-all"
                />
                <p className="mt-2 text-xs text-gray-400 flex items-center gap-1">
                  <svg className="w-3 h-3" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 15v2m-6 4h12a2 2 0 002-2v-6a2 2 0 00-2-2H6a2 2 0 00-2 2v6a2 2 0 002 2zm10-10V7a4 4 0 00-8 0v4h8z" />
                  </svg>
                  Your key is stored locally and never sent to our servers
                </p>
              </div>
            )}

            <button
              onClick={completeSetup}
              className="w-full px-6 py-3.5 bg-gray-900 text-white rounded-xl font-semibold hover:bg-gray-800 transition-colors"
            >
              {aiProvider !== "none" && !apiKey ? "Skip for now" : "Complete Setup"}
            </button>
          </div>
        </div>
      </div>
    );
  }

  return (
    <div className="min-h-screen bg-gray-50 flex items-center justify-center p-6">
      <div className="max-w-md w-full">
        <div className="bg-white rounded-3xl p-10 shadow-sm text-center">
          <div className="w-20 h-20 mx-auto mb-6 bg-green-500 rounded-2xl flex items-center justify-center">
            <svg className="w-10 h-10 text-white" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2.5} d="M5 13l4 4L19 7" />
            </svg>
          </div>
          <h1 className="text-2xl font-bold text-gray-900 mb-2">
            You're all set!
          </h1>
          <p className="text-gray-500 mb-2">
            Press <kbd className="px-2 py-1 bg-gray-100 rounded text-sm font-mono">⌘+Shift+Space</kbd> to record
          </p>
          <p className="text-gray-400 text-sm mb-8">
            or click the microphone button
          </p>
          <button
            onClick={onComplete}
            className="w-full px-6 py-3.5 bg-gray-900 text-white rounded-xl font-semibold hover:bg-gray-800 transition-colors"
          >
            Start Using Whiskey
          </button>
        </div>
      </div>
    </div>
  );
}
