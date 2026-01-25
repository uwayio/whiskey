import { useState, useEffect, useMemo, useCallback, useRef } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import Settings from "./components/Settings";
import FloatingIndicator from "./components/FloatingIndicator";
import History from "./components/History";
import Onboarding from "./components/Onboarding";
import Sidebar from "./components/Sidebar";
import Tutorial from "./components/Tutorial";
import Vocabulary from "./components/Vocabulary";

type View = "main" | "settings" | "history" | "vocabulary" | "onboarding";

const TUTORIAL_COMPLETE_KEY = "whiskey_tutorial_complete";
const HISTORY_STORAGE_KEY = "whiskey_history";

interface TranscriptionResult {
  text: string;
  enhanced_text: string | null;
  mode: "transcribe" | "prompt";
  timestamp: number;
}

interface RecordingState {
  recording: boolean;
  mode: "transcribe" | "prompt";
}

interface Stats {
  totalRecordings: number;
  totalMinutes: number;
  totalWords: number;
  avgWordsPerMinute: number;
}

interface CalibrationSample {
  sentence_id: number;
  expected_text: string;
  audio_samples: number[];
}

function App() {
  const [view, setView] = useState<View>("main");
  const [isRecording, setIsRecording] = useState(false);
  const [recordingMode, setRecordingMode] = useState<"transcribe" | "prompt">("transcribe");
  const [transcriptionText, setTranscriptionText] = useState("");
  const [lastMode, setLastMode] = useState<"transcribe" | "prompt">("transcribe");
  const [showIndicator, setShowIndicator] = useState(false);
  const [, setIsConfigured] = useState(false);
  const [history, setHistory] = useState<TranscriptionResult[]>(() => {
    // Load history from localStorage on initial render
    try {
      const saved = localStorage.getItem(HISTORY_STORAGE_KEY);
      if (saved) {
        return JSON.parse(saved);
      }
    } catch (e) {
      console.error("Failed to load history:", e);
    }
    return [];
  });
  const [error, setError] = useState<string | null>(null);
  const [showTutorial, setShowTutorial] = useState(false);
  const saveTimeoutRef = useRef<ReturnType<typeof setTimeout> | null>(null);

  // Memoize stats calculation to avoid recalculating on every render
  const stats = useMemo<Stats>(() => {
    const totalRecordings = history.length;
    const totalWords = history.reduce((acc, item) => {
      const text = item.enhanced_text || item.text;
      return acc + text.split(/\s+/).filter(Boolean).length;
    }, 0);
    const totalMinutes = Math.round(totalRecordings * 0.5);
    const avgWordsPerMinute = totalMinutes > 0 ? Math.round(totalWords / totalMinutes) : 0;
    return { totalRecordings, totalMinutes, totalWords, avgWordsPerMinute };
  }, [history]);

  useEffect(() => {
    checkConfiguration();

    // Set up event listeners with cleanup
    const unlisteners: Promise<() => void>[] = [];

    unlisteners.push(
      listen<RecordingState>("recording-state", (event) => {
        setIsRecording(event.payload.recording);
        setRecordingMode(event.payload.mode);
        setShowIndicator(event.payload.recording);
      })
    );

    unlisteners.push(
      listen<TranscriptionResult>("transcription-complete", (event) => {
        const resultText = event.payload.enhanced_text || event.payload.text;
        setTranscriptionText(resultText);
        setLastMode(event.payload.mode);
        // Only add to history if there's actual text
        if (resultText.trim().length > 0) {
          setHistory((prev) => [event.payload, ...prev]);
        }
        setShowIndicator(true);
        setError(null);
        setTimeout(() => setShowIndicator(false), 3000);
      })
    );

    unlisteners.push(
      listen<string>("transcription-error", (event) => {
        console.error("Transcription error:", event.payload);
        setError(event.payload);
        setShowIndicator(false);
        setTimeout(() => setError(null), 5000);
      })
    );

    // Cleanup on unmount
    return () => {
      unlisteners.forEach((unlisten) => unlisten.then((fn) => fn()));
    };
  }, []);

  // Debounced localStorage persistence
  useEffect(() => {
    // Clear any pending save
    if (saveTimeoutRef.current) {
      clearTimeout(saveTimeoutRef.current);
    }

    // Debounce localStorage writes to reduce overhead
    saveTimeoutRef.current = setTimeout(() => {
      try {
        const toSave = history.slice(0, 100);
        localStorage.setItem(HISTORY_STORAGE_KEY, JSON.stringify(toSave));
      } catch (e) {
        console.error("Failed to save history:", e);
      }
    }, 500);

    return () => {
      if (saveTimeoutRef.current) {
        clearTimeout(saveTimeoutRef.current);
      }
    };
  }, [history]);

  async function checkConfiguration() {
    try {
      const configured = await invoke<boolean>("is_configured");
      setIsConfigured(configured);
      if (!configured) {
        setView("onboarding");
      }
    } catch (e) {
      console.error("Failed to check configuration:", e);
    }
  }

  const handleStartRecording = useCallback(async () => {
    try {
      console.log("[DEBUG] handleStartRecording called");
      await invoke("start_recording");
      console.log("[DEBUG] start_recording invoke completed");
    } catch (e) {
      console.error("Failed to start recording:", e);
      setError(String(e));
    }
  }, []);

  const handleStopRecording = useCallback(async () => {
    try {
      console.log("[DEBUG] handleStopRecording called");
      await invoke("stop_recording");
      console.log("[DEBUG] stop_recording invoke completed");
    } catch (e) {
      console.error("Failed to stop recording:", e);
      setError(String(e));
    }
  }, []);

  async function handleStartCalibration(samples: CalibrationSample[]) {
    try {
      await invoke("start_calibration", { samples });
    } catch (e) {
      console.error("Failed to start calibration:", e);
    }
  }

  if (view === "onboarding") {
    return (
      <Onboarding
        onComplete={() => {
          setIsConfigured(true);
          setView("main");
          // Start tutorial after onboarding if not completed before
          if (!localStorage.getItem(TUTORIAL_COMPLETE_KEY)) {
            setShowTutorial(true);
          }
        }}
      />
    );
  }

  const completeTutorial = useCallback(() => {
    setShowTutorial(false);
    localStorage.setItem(TUTORIAL_COMPLETE_KEY, "true");
  }, []);

  const handleStartTutorial = useCallback(() => setShowTutorial(true), []);

  const handleCopyTranscription = useCallback(() => {
    navigator.clipboard.writeText(transcriptionText);
  }, [transcriptionText]);

  return (
    <div className="flex h-screen bg-gray-50">
      <Sidebar currentView={view} onViewChange={setView} onStartTutorial={handleStartTutorial} />

      <main className="flex-1 overflow-auto p-6">
        {view === "settings" ? (
          <Settings onBack={() => setView("main")} />
        ) : view === "history" ? (
          <History history={history} onBack={() => setView("main")} />
        ) : view === "vocabulary" ? (
          <Vocabulary onBack={() => setView("main")} />
        ) : (
          <div className="max-w-4xl mx-auto space-y-6">
            {/* Stats Cards */}
            <div className="grid grid-cols-2 lg:grid-cols-4 gap-4">
              <div className="bg-white rounded-2xl p-5 shadow-sm">
                <div className="flex items-center gap-2 text-gray-500 text-sm mb-1">
                  <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M19 11a7 7 0 01-7 7m0 0a7 7 0 01-7-7m7 7v4m0 0H8m4 0h4m-4-8a3 3 0 01-3-3V5a3 3 0 116 0v6a3 3 0 01-3 3z" />
                  </svg>
                  <span>Recordings</span>
                </div>
                <div className="text-2xl font-semibold text-gray-900">{stats.totalRecordings}</div>
              </div>

              <div className="bg-white rounded-2xl p-5 shadow-sm">
                <div className="flex items-center gap-2 text-gray-500 text-sm mb-1">
                  <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 8v4l3 3m6-3a9 9 0 11-18 0 9 9 0 0118 0z" />
                  </svg>
                  <span>Total Time</span>
                </div>
                <div className="text-2xl font-semibold text-gray-900">
                  {stats.totalMinutes} <span className="text-base font-normal text-gray-500">min</span>
                </div>
              </div>

              <div className="bg-white rounded-2xl p-5 shadow-sm">
                <div className="flex items-center gap-2 text-gray-500 text-sm mb-1">
                  <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 12h6m-6 4h6m2 5H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z" />
                  </svg>
                  <span>Words</span>
                </div>
                <div className="text-2xl font-semibold text-gray-900">{stats.totalWords}</div>
              </div>

              <div className="bg-white rounded-2xl p-5 shadow-sm">
                <div className="flex items-center gap-2 text-gray-500 text-sm mb-1">
                  <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M13 10V3L4 14h7v7l9-11h-7z" />
                  </svg>
                  <span>Speed</span>
                </div>
                <div className="text-2xl font-semibold text-gray-900">
                  {stats.avgWordsPerMinute} <span className="text-base font-normal text-gray-500">wpm</span>
                </div>
              </div>
            </div>

            {/* Recording Card */}
            <div className="bg-white rounded-2xl p-8 shadow-sm">
              <div className="text-center">
                <h2 className="text-xl font-semibold text-gray-900 mb-2">Voice Recording</h2>
                <p className="text-gray-500 mb-8">Hold the button to record, release to transcribe</p>

                <button
                  onMouseDown={handleStartRecording}
                  onMouseUp={handleStopRecording}
                  onMouseLeave={handleStopRecording}
                  onTouchStart={handleStartRecording}
                  onTouchEnd={handleStopRecording}
                  data-tutorial="record-button"
                  className={`w-28 h-28 rounded-full transition-all duration-200 flex items-center justify-center mx-auto ${
                    isRecording
                      ? "bg-red-500 scale-110 shadow-lg shadow-red-500/30"
                      : "bg-gradient-to-br from-orange-400 to-orange-500 hover:from-orange-500 hover:to-orange-600 hover:scale-105 shadow-lg shadow-orange-500/20"
                  }`}
                >
                  <svg
                    className="w-12 h-12 text-white"
                    fill="currentColor"
                    viewBox="0 0 24 24"
                  >
                    <path d="M12 14c1.66 0 3-1.34 3-3V5c0-1.66-1.34-3-3-3S9 3.34 9 5v6c0 1.66 1.34 3 3 3z" />
                    <path d="M17 11c0 2.76-2.24 5-5 5s-5-2.24-5-5H5c0 3.53 2.61 6.43 6 6.92V21h2v-3.08c3.39-.49 6-3.39 6-6.92h-2z" />
                  </svg>
                </button>

                <p className="mt-6 text-sm text-gray-400">
                  {isRecording
                    ? recordingMode === "prompt"
                      ? "Prompt mode: Speak your instruction..."
                      : "Recording... Release to stop"
                    : "Or press ⌘+Shift+Space"}
                </p>
                {isRecording && recordingMode === "prompt" && (
                  <p className="mt-2 text-xs text-purple-500">
                    Text selected - your voice will transform it
                  </p>
                )}

                {/* Test button for debugging */}
                <button
                  onClick={async () => {
                    try {
                      console.log("Running test_transcription...");
                      await invoke("test_transcription");
                      console.log("test_transcription invoked");
                    } catch (e) {
                      console.error("test_transcription failed:", e);
                    }
                  }}
                  className="mt-4 px-4 py-2 text-xs bg-gray-200 hover:bg-gray-300 rounded-lg text-gray-600"
                >
                  Test Transcription (Debug)
                </button>
              </div>
            </div>

            {/* Latest Transcription Card */}
            {transcriptionText && (
              <div className="bg-white rounded-2xl p-6 shadow-sm" data-tutorial="transcription-area">
                <div className="flex items-center justify-between mb-4">
                  <div className="flex items-center gap-2">
                    <h3 className="font-semibold text-gray-900">
                      {lastMode === "prompt" ? "Transformed Text" : "Latest Transcription"}
                    </h3>
                    {lastMode === "prompt" && (
                      <span className="text-xs bg-purple-100 text-purple-600 px-2 py-0.5 rounded-full">
                        AI Transformed
                      </span>
                    )}
                  </div>
                  <button
                    onClick={handleCopyTranscription}
                    className="text-gray-400 hover:text-gray-600 p-2 hover:bg-gray-100 rounded-lg transition-colors"
                    title="Copy to clipboard"
                  >
                    <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                      <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M8 16H6a2 2 0 01-2-2V6a2 2 0 012-2h8a2 2 0 012 2v2m-6 12h8a2 2 0 002-2v-8a2 2 0 00-2-2h-8a2 2 0 00-2 2v8a2 2 0 002 2z" />
                    </svg>
                  </button>
                </div>
                <p className="text-gray-700 leading-relaxed">{transcriptionText}</p>
              </div>
            )}

            {/* Quick Tips Card */}
            <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
              <div className="bg-gradient-to-br from-purple-50 to-purple-100 rounded-2xl p-6" data-tutorial="prompt-mode-tip">
                <div className="flex items-start gap-4">
                  <div className="w-12 h-12 bg-white rounded-xl flex items-center justify-center shadow-sm">
                    <svg className="w-6 h-6 text-purple-500" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                      <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M8 9l3 3-3 3m5 0h3M5 20h14a2 2 0 002-2V6a2 2 0 00-2-2H5a2 2 0 00-2 2v12a2 2 0 002 2z" />
                    </svg>
                  </div>
                  <div>
                    <h4 className="font-semibold text-gray-900 mb-1">Prompt Mode</h4>
                    <p className="text-sm text-gray-600">
                      Select text, then record to transform it with voice commands.
                    </p>
                  </div>
                </div>
              </div>

              <div className="bg-gradient-to-br from-orange-50 to-orange-100 rounded-2xl p-6">
                <div className="flex items-start gap-4">
                  <div className="w-12 h-12 bg-white rounded-xl flex items-center justify-center shadow-sm">
                    <svg className="w-6 h-6 text-orange-500" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                      <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M13 10V3L4 14h7v7l9-11h-7z" />
                    </svg>
                  </div>
                  <div>
                    <h4 className="font-semibold text-gray-900 mb-1">AI Enhancement</h4>
                    <p className="text-sm text-gray-600">
                      Add an API key in settings to improve transcription quality.
                    </p>
                  </div>
                </div>
              </div>

              <div className="bg-gradient-to-br from-blue-50 to-blue-100 rounded-2xl p-6">
                <div className="flex items-start gap-4">
                  <div className="w-12 h-12 bg-white rounded-xl flex items-center justify-center shadow-sm">
                    <svg className="w-6 h-6 text-blue-500" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                      <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15 15l-2 5L9 9l11 4-5 2zm0 0l5 5M7.188 2.239l.777 2.897M5.136 7.965l-2.898-.777M13.95 4.05l-2.122 2.122m-5.657 5.656l-2.12 2.122" />
                    </svg>
                  </div>
                  <div>
                    <h4 className="font-semibold text-gray-900 mb-1">Auto-Paste</h4>
                    <p className="text-sm text-gray-600">
                      Results are automatically copied and pasted.
                    </p>
                  </div>
                </div>
              </div>
            </div>
          </div>
        )}
      </main>

      {showIndicator && (
        <FloatingIndicator isRecording={isRecording} text={transcriptionText} mode={recordingMode} />
      )}

      {/* Error Toast */}
      {error && (
        <div className="fixed bottom-6 left-1/2 -translate-x-1/2 px-6 py-3 bg-red-500 text-white rounded-xl shadow-lg max-w-md text-center">
          {error}
        </div>
      )}

      {/* Interactive Tutorial */}
      {showTutorial && (
        <Tutorial
          onComplete={completeTutorial}
          isRecording={isRecording}
          currentView={view as "main" | "settings" | "history" | "vocabulary"}
          onStartCalibration={handleStartCalibration}
        />
      )}
    </div>
  );
}

export default App;
