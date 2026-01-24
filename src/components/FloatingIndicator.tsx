interface Props {
  isRecording: boolean;
  text: string;
  mode?: "transcribe" | "prompt";
}

export default function FloatingIndicator({ isRecording, text, mode = "transcribe" }: Props) {
  const isPromptMode = mode === "prompt";

  return (
    <div className="fixed bottom-8 left-1/2 transform -translate-x-1/2 z-50">
      <div
        className={`px-6 py-3 rounded-full shadow-lg backdrop-blur-sm transition-all duration-300 ${
          isRecording
            ? isPromptMode
              ? "bg-purple-500/90 text-white animate-pulse"
              : "bg-red-500/90 text-white animate-pulse"
            : "bg-white/90 dark:bg-gray-800/90 text-gray-800 dark:text-gray-200"
        }`}
      >
        {isRecording ? (
          <div className="flex items-center gap-3">
            <span className="w-3 h-3 bg-white rounded-full animate-pulse" />
            <span className="font-medium">
              {isPromptMode ? "Listening for instruction..." : "Recording..."}
            </span>
          </div>
        ) : (
          <div className="flex items-center gap-3">
            <svg
              className={`w-5 h-5 ${isPromptMode ? "text-purple-500" : "text-green-500"}`}
              fill="none"
              stroke="currentColor"
              viewBox="0 0 24 24"
            >
              <path
                strokeLinecap="round"
                strokeLinejoin="round"
                strokeWidth={2}
                d="M5 13l4 4L19 7"
              />
            </svg>
            <span className="max-w-xs truncate">{text || "Copied to clipboard"}</span>
          </div>
        )}
      </div>
    </div>
  );
}
