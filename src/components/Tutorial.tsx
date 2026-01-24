import { useState, useEffect } from "react";

interface TutorialStep {
  id: string;
  title: string;
  description: string;
  targetSelector?: string;
  action?: "click" | "record" | "navigate";
  waitForInteraction?: boolean;
}

const tutorialSteps: TutorialStep[] = [
  {
    id: "welcome",
    title: "Welcome to Whiskey!",
    description: "Let's take a quick tour of the app. You can interact with features as we go.",
  },
  {
    id: "record",
    title: "Record Your Voice",
    description: "Click the microphone button or press ⌘+Shift+Space to start recording. Try it now!",
    targetSelector: "[data-tutorial='record-button']",
    action: "record",
    waitForInteraction: true,
  },
  {
    id: "transcription",
    title: "See Your Transcription",
    description: "After recording, your speech is transcribed locally using Whisper AI. The text appears here and is copied to your clipboard.",
    targetSelector: "[data-tutorial='transcription-area']",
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
  currentView: "main" | "settings" | "history";
}

export default function Tutorial({ onComplete, isRecording, currentView }: Props) {
  const [currentStep, setCurrentStep] = useState(0);
  const [highlightPosition, setHighlightPosition] = useState<DOMRect | null>(null);
  const [hasInteracted, setHasInteracted] = useState(false);

  const step = tutorialSteps[currentStep];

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

      // Re-check position periodically for dynamic content
      const interval = setInterval(updatePosition, 100);

      return () => {
        window.removeEventListener("resize", updatePosition);
        clearInterval(interval);
      };
    } else {
      setHighlightPosition(null);
    }
  }, [step.targetSelector, currentView]);

  // Track interactions
  useEffect(() => {
    if (step.id === "record" && isRecording) {
      setHasInteracted(true);
    }
  }, [isRecording, step.id]);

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
        {highlightPosition && (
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
      <div className="fixed z-50 pointer-events-auto" style={getCardPosition(highlightPosition)}>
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

          {/* Interaction hint */}
          {step.waitForInteraction && !hasInteracted && (
            <div className="flex items-center gap-2 text-orange-500 text-sm mb-4">
              <svg className="w-4 h-4 animate-bounce" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15 15l-2 5L9 9l11 4-5 2zm0 0l5 5M7.188 2.239l.777 2.897M5.136 7.965l-2.898-.777M13.95 4.05l-2.122 2.122m-5.657 5.656l-2.12 2.122" />
              </svg>
              <span>Try it now!</span>
            </div>
          )}

          {hasInteracted && step.waitForInteraction && (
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
              disabled={!canProceed}
              className={`px-4 py-2 rounded-xl text-sm font-medium transition-colors ${
                canProceed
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

function getCardPosition(highlightPosition: DOMRect | null): React.CSSProperties {
  if (!highlightPosition) {
    // Center the card when no element is highlighted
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
