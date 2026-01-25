import { useState, useEffect, useCallback } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

const CALIBRATION_SENTENCES = [
  "The quick brown fox jumps over the lazy dog.",
  "Please call Stella and ask her to bring these things.",
  "She sells seashells by the seashore.",
];

interface TutorialStep {
  id: string;
  title: string;
  description: string;
  targetSelector?: string;
  action?: "click" | "record" | "navigate" | "calibrate";
  waitForInteraction?: boolean;
  calibrationSentence?: string;
  calibrationIndex?: number;
}

interface CalibrationSample {
  sentence_id: number;
  expected_text: string;
  audio_samples: number[];
}

const tutorialSteps: TutorialStep[] = [
  {
    id: "welcome",
    title: "Welcome to Whiskey!",
    description: "Let's optimize Whiskey for your unique voice — something no other dictation app does.",
  },
  {
    id: "calibrate-1",
    title: "Voice Calibration (1/3)",
    description: "Hold the button and read this sentence aloud:",
    targetSelector: "[data-tutorial='calibration-record-button']",
    action: "calibrate",
    waitForInteraction: true,
    calibrationSentence: CALIBRATION_SENTENCES[0],
    calibrationIndex: 0,
  },
  {
    id: "calibrate-2",
    title: "Voice Calibration (2/3)",
    description: "Great! Now read this one:",
    targetSelector: "[data-tutorial='calibration-record-button']",
    action: "calibrate",
    waitForInteraction: true,
    calibrationSentence: CALIBRATION_SENTENCES[1],
    calibrationIndex: 1,
  },
  {
    id: "calibrate-3",
    title: "Voice Calibration (3/3)",
    description: "Last one:",
    targetSelector: "[data-tutorial='calibration-record-button']",
    action: "calibrate",
    waitForInteraction: true,
    calibrationSentence: CALIBRATION_SENTENCES[2],
    calibrationIndex: 2,
  },
  {
    id: "transcription",
    title: "Calibration Complete!",
    description: "Whiskey is now tuned to your voice. You'll see accuracy improvements immediately. You can recalibrate anytime in Settings if you change microphones.",
    targetSelector: "[data-tutorial='transcription-area']",
  },
  {
    id: "prompt-mode",
    title: "AI Prompt Mode",
    description: "Want to transform text with your voice? Select any text in any app, then use the hotkey. Speak a command like \"make this more formal\" or \"translate to Spanish\" and the AI will transform your selection.",
    targetSelector: "[data-tutorial='prompt-mode-tip']",
  },
  {
    id: "history",
    title: "View History",
    description: "Click the history icon to see all your past transcriptions.",
    targetSelector: "[data-tutorial='history-button']",
    action: "navigate",
    waitForInteraction: true,
  },
  {
    id: "settings",
    title: "Customize Settings",
    description: "Click the settings icon to configure AI enhancement, change the Whisper model, or adjust recording preferences.",
    targetSelector: "[data-tutorial='settings-button']",
    action: "navigate",
    waitForInteraction: true,
  },
  {
    id: "complete",
    title: "You're All Set!",
    description: "You now know the basics. Press ⌘+Shift+Space anytime to record from anywhere on your Mac.",
  },
];

interface Props {
  onComplete: () => void;
  isRecording: boolean;
  currentView: "main" | "settings" | "history" | "vocabulary";
  lastTranscription?: string;
  onStartCalibration?: (samples: CalibrationSample[]) => void;
}

export default function Tutorial({ onComplete, isRecording: _externalRecording, currentView, lastTranscription: _lastTranscription, onStartCalibration }: Props) {
  const [currentStep, setCurrentStep] = useState(0);
  const [highlightPosition, setHighlightPosition] = useState<DOMRect | null>(null);
  const [hasInteracted, setHasInteracted] = useState(false);
  const [calibrationSamples, setCalibrationSamples] = useState<CalibrationSample[]>([]);
  const [isRecordingCalibration, setIsRecordingCalibration] = useState(false);
  const [isProcessingAudio, setIsProcessingAudio] = useState(false);
  const [calibrationStarted, setCalibrationStarted] = useState(false);

  const step = tutorialSteps[currentStep];
  const isCalibrationStep = step.action === "calibrate";

  // Update highlight position when step changes
  useEffect(() => {
    if (step.targetSelector) {
      const updatePosition = () => {
        const element = document.querySelector(step.targetSelector!);
        if (element) {
          setHighlightPosition(element.getBoundingClientRect());
        }
      };

      updatePosition();
      window.addEventListener("resize", updatePosition);
      const interval = setInterval(updatePosition, 100);

      return () => {
        window.removeEventListener("resize", updatePosition);
        clearInterval(interval);
      };
    } else {
      setHighlightPosition(null);
    }
  }, [step.targetSelector, currentView, isCalibrationStep]);

  // Listen for recording state changes (from global hotkey)
  useEffect(() => {
    const unlisteners: Promise<() => void>[] = [];

    unlisteners.push(
      listen<{ recording: boolean }>("recording-state", (event) => {
        if (isCalibrationStep && event.payload.recording) {
          setIsRecordingCalibration(true);
        }
      })
    );

    return () => {
      unlisteners.forEach((unlisten) => unlisten.then((fn) => fn()));
    };
  }, [isCalibrationStep]);

  // Track view changes for navigation steps
  useEffect(() => {
    if (step.id === "history" && currentView === "history") {
      setHasInteracted(true);
    }
    if (step.id === "settings" && currentView === "settings") {
      setHasInteracted(true);
    }
  }, [currentView, step.id]);

  // Auto-advance after interaction
  useEffect(() => {
    if (hasInteracted && step.waitForInteraction) {
      const timeout = setTimeout(() => {
        nextStep();
      }, 1500);
      return () => clearTimeout(timeout);
    }
  }, [hasInteracted, step.waitForInteraction]);

  // Start calibration when we have all samples and move to transcription step
  useEffect(() => {
    if (step.id === "transcription" && calibrationSamples.length > 0 && onStartCalibration && !calibrationStarted) {
      console.log(`[Tutorial] Starting calibration with ${calibrationSamples.length} samples`);
      setCalibrationStarted(true);
      onStartCalibration(calibrationSamples);
    }
  }, [step.id, calibrationSamples, onStartCalibration, calibrationStarted]);

  const handleStartCalibrationRecording = useCallback(async () => {
    if (isRecordingCalibration || isProcessingAudio) return;

    try {
      console.log("[Tutorial] Starting calibration recording");
      setIsRecordingCalibration(true);
      await invoke("start_recording");
    } catch (e) {
      console.error("[Tutorial] Failed to start recording:", e);
      setIsRecordingCalibration(false);
    }
  }, [isRecordingCalibration, isProcessingAudio]);

  const handleStopCalibrationRecording = useCallback(async () => {
    if (!isRecordingCalibration || isProcessingAudio) return;

    if (step.calibrationIndex === undefined || step.calibrationSentence === undefined) {
      return;
    }

    try {
      console.log("[Tutorial] Stopping calibration recording");
      setIsRecordingCalibration(false);
      setIsProcessingAudio(true);

      // Get audio data for calibration (doesn't transcribe)
      const audioSamples = await invoke<number[]>("stop_recording_for_calibration");

      if (audioSamples && audioSamples.length > 0) {
        console.log(`[Tutorial] Collected ${audioSamples.length} audio samples for sentence ${step.calibrationIndex}`);
        const sample: CalibrationSample = {
          sentence_id: step.calibrationIndex,
          expected_text: step.calibrationSentence,
          audio_samples: audioSamples,
        };

        setCalibrationSamples(prev => [...prev, sample]);
        setHasInteracted(true);
      } else {
        console.warn("[Tutorial] No audio samples collected");
      }
    } catch (e) {
      console.error("[Tutorial] Failed to stop recording:", e);
    } finally {
      setIsProcessingAudio(false);
    }
  }, [isRecordingCalibration, isProcessingAudio, step.calibrationIndex, step.calibrationSentence]);

  function nextStep() {
    setHasInteracted(false);
    if (currentStep < tutorialSteps.length - 1) {
      setCurrentStep(currentStep + 1);
    } else {
      onComplete();
    }
  }

  function skipTutorial() {
    onComplete();
  }

  const isLastStep = currentStep === tutorialSteps.length - 1;
  const canProceed = !step.waitForInteraction || hasInteracted;

  return (
    <>
      {/* Overlay - pointer-events: none allows clicks to pass through to UI */}
      <div className="fixed inset-0 z-40 pointer-events-none">
        {/* Semi-transparent backdrop with cutout for highlighted element */}
        <svg className="absolute inset-0 w-full h-full">
          <defs>
            <mask id="tutorial-mask">
              <rect x="0" y="0" width="100%" height="100%" fill="white" />
              {highlightPosition && (
                <rect
                  x={highlightPosition.left - 8}
                  y={highlightPosition.top - 8}
                  width={highlightPosition.width + 16}
                  height={highlightPosition.height + 16}
                  rx="12"
                  fill="black"
                />
              )}
            </mask>
          </defs>
          <rect
            x="0"
            y="0"
            width="100%"
            height="100%"
            fill="rgba(0, 0, 0, 0.5)"
            mask="url(#tutorial-mask)"
          />
        </svg>

        {/* Highlight ring around target element */}
        {highlightPosition && !isCalibrationStep && (
          <div
            className="absolute border-2 border-orange-400 rounded-xl animate-pulse"
            style={{
              left: highlightPosition.left - 8,
              top: highlightPosition.top - 8,
              width: highlightPosition.width + 16,
              height: highlightPosition.height + 16,
            }}
          />
        )}
      </div>

      {/* Tutorial card */}
      <div className="fixed z-50 pointer-events-auto" style={getCardPosition(highlightPosition, isCalibrationStep)}>
        <div className="bg-white rounded-2xl shadow-2xl p-6 max-w-sm">
          {/* Progress dots */}
          <div className="flex items-center gap-1.5 mb-4">
            {tutorialSteps.map((_, index) => (
              <div
                key={index}
                className={`h-1.5 rounded-full transition-all ${
                  index === currentStep
                    ? "w-6 bg-orange-500"
                    : index < currentStep
                    ? "w-1.5 bg-orange-300"
                    : "w-1.5 bg-gray-200"
                }`}
              />
            ))}
          </div>

          {/* Content */}
          <h3 className="text-lg font-semibold text-gray-900 mb-2">{step.title}</h3>
          <p className="text-gray-600 text-sm mb-4">{step.description}</p>

          {/* Calibration sentence and record button */}
          {step.calibrationSentence && (
            <div className="my-4">
              <div className="p-4 bg-orange-50 rounded-xl border-2 border-orange-200 mb-4">
                <p className="text-lg font-medium text-gray-900 italic">
                  "{step.calibrationSentence}"
                </p>
              </div>

              {/* Calibration record button */}
              <div className="flex justify-center">
                <button
                  data-tutorial="calibration-record-button"
                  onMouseDown={handleStartCalibrationRecording}
                  onMouseUp={handleStopCalibrationRecording}
                  onMouseLeave={handleStopCalibrationRecording}
                  onTouchStart={handleStartCalibrationRecording}
                  onTouchEnd={handleStopCalibrationRecording}
                  disabled={isProcessingAudio || hasInteracted}
                  className={`w-20 h-20 rounded-full transition-all duration-200 flex items-center justify-center ${
                    hasInteracted
                      ? "bg-green-500 cursor-default"
                      : isRecordingCalibration
                      ? "bg-red-500 scale-110 shadow-lg shadow-red-500/30"
                      : isProcessingAudio
                      ? "bg-blue-400 cursor-wait"
                      : "bg-gradient-to-br from-orange-400 to-orange-500 hover:from-orange-500 hover:to-orange-600 hover:scale-105 shadow-lg shadow-orange-500/20"
                  }`}
                >
                  {hasInteracted ? (
                    <svg className="w-8 h-8 text-white" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                      <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={3} d="M5 13l4 4L19 7" />
                    </svg>
                  ) : isProcessingAudio ? (
                    <svg className="w-8 h-8 text-white animate-spin" fill="none" viewBox="0 0 24 24">
                      <circle className="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" strokeWidth="4"></circle>
                      <path className="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"></path>
                    </svg>
                  ) : (
                    <svg className="w-8 h-8 text-white" fill="currentColor" viewBox="0 0 24 24">
                      <path d="M12 14c1.66 0 3-1.34 3-3V5c0-1.66-1.34-3-3-3S9 3.34 9 5v6c0 1.66 1.34 3 3 3z" />
                      <path d="M17 11c0 2.76-2.24 5-5 5s-5-2.24-5-5H5c0 3.53 2.61 6.43 6 6.92V21h2v-3.08c3.39-.49 6-3.39 6-6.92h-2z" />
                    </svg>
                  )}
                </button>
              </div>

              {!hasInteracted && !isRecordingCalibration && !isProcessingAudio && (
                <p className="text-center text-sm text-gray-500 mt-2">
                  Hold to record
                </p>
              )}
              {isRecordingCalibration && (
                <p className="text-center text-sm text-red-500 mt-2 animate-pulse">
                  Recording... Release when done
                </p>
              )}
            </div>
          )}

          {/* Interaction hint for non-calibration steps */}
          {step.waitForInteraction && !hasInteracted && !isCalibrationStep && !isProcessingAudio && (
            <div className="flex items-center gap-2 text-orange-500 text-sm mb-4">
              <svg className="w-4 h-4 animate-bounce" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15 15l-2 5L9 9l11 4-5 2zm0 0l5 5M7.188 2.239l.777 2.897M5.136 7.965l-2.898-.777M13.95 4.05l-2.122 2.122m-5.657 5.656l-2.12 2.122" />
              </svg>
              <span>Try it now!</span>
            </div>
          )}

          {hasInteracted && step.waitForInteraction && !isCalibrationStep && (
            <div className="flex items-center gap-2 text-green-500 text-sm mb-4">
              <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M5 13l4 4L19 7" />
              </svg>
              <span>Great job!</span>
            </div>
          )}

          {/* Buttons */}
          <div className="flex items-center justify-between">
            <button
              onClick={skipTutorial}
              className="text-sm text-gray-400 hover:text-gray-600 transition-colors"
            >
              Skip tutorial
            </button>
            <button
              onClick={nextStep}
              disabled={!canProceed || isProcessingAudio}
              className={`px-4 py-2 rounded-xl text-sm font-medium transition-colors ${
                canProceed && !isProcessingAudio
                  ? "bg-orange-500 text-white hover:bg-orange-600"
                  : "bg-gray-100 text-gray-400 cursor-not-allowed"
              }`}
            >
              {isLastStep ? "Finish" : step.waitForInteraction && !hasInteracted ? "Waiting..." : "Next"}
            </button>
          </div>
        </div>
      </div>
    </>
  );
}

function getCardPosition(highlightPosition: DOMRect | null, isCalibrationStep: boolean): React.CSSProperties {
  // For calibration steps, center the card since the button is inside the card
  if (!highlightPosition || isCalibrationStep) {
    return {
      left: "50%",
      top: "50%",
      transform: "translate(-50%, -50%)",
    };
  }

  const padding = 20;
  const cardWidth = 350;
  const cardHeight = 200;
  const windowWidth = window.innerWidth;
  const windowHeight = window.innerHeight;

  // Try to position below the element first
  if (highlightPosition.bottom + padding + cardHeight < windowHeight) {
    return {
      left: Math.min(
        Math.max(padding, highlightPosition.left),
        windowWidth - cardWidth - padding
      ),
      top: highlightPosition.bottom + padding,
    };
  }

  // Try above the element
  if (highlightPosition.top - padding - cardHeight > 0) {
    return {
      left: Math.min(
        Math.max(padding, highlightPosition.left),
        windowWidth - cardWidth - padding
      ),
      top: highlightPosition.top - padding - cardHeight,
    };
  }

  // Try to the right
  if (highlightPosition.right + padding + cardWidth < windowWidth) {
    return {
      left: highlightPosition.right + padding,
      top: Math.min(
        Math.max(padding, highlightPosition.top),
        windowHeight - cardHeight - padding
      ),
    };
  }

  // Default to the left
  return {
    left: Math.max(padding, highlightPosition.left - cardWidth - padding),
    top: Math.min(
      Math.max(padding, highlightPosition.top),
      windowHeight - cardHeight - padding
    ),
  };
}
