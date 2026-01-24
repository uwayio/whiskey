import { memo, useCallback } from "react";

interface TranscriptionResult {
  text: string;
  enhanced_text: string | null;
  mode: "transcribe" | "prompt";
  timestamp: number;
}

interface Props {
  history: TranscriptionResult[];
  onBack: () => void;
}

// Move formatTime outside to avoid recreation
function formatTime(timestamp: number): string {
  const date = new Date(timestamp);
  const now = new Date();
  const isToday = date.toDateString() === now.toDateString();

  if (isToday) {
    return date.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
  }
  return date.toLocaleDateString([], { month: 'short', day: 'numeric', hour: '2-digit', minute: '2-digit' });
}

// Memoized history item component
const HistoryItem = memo(function HistoryItem({ item }: { item: TranscriptionResult }) {
  const handleCopy = useCallback(async () => {
    try {
      await navigator.clipboard.writeText(item.enhanced_text || item.text);
    } catch (e) {
      console.error("Failed to copy:", e);
    }
  }, [item.enhanced_text, item.text]);

  return (
    <div className="bg-white rounded-2xl p-5 shadow-sm hover:shadow-md transition-shadow">
      <div className="flex justify-between items-start mb-3">
        <div className="flex items-center gap-2">
          <div className="w-8 h-8 bg-orange-100 rounded-lg flex items-center justify-center">
            <svg className="w-4 h-4 text-orange-500" fill="currentColor" viewBox="0 0 24 24">
              <path d="M12 14c1.66 0 3-1.34 3-3V5c0-1.66-1.34-3-3-3S9 3.34 9 5v6c0 1.66 1.34 3 3 3z" />
              <path d="M17 11c0 2.76-2.24 5-5 5s-5-2.24-5-5H5c0 3.53 2.61 6.43 6 6.92V21h2v-3.08c3.39-.49 6-3.39 6-6.92h-2z" />
            </svg>
          </div>
          <span className="text-sm text-gray-500">
            {formatTime(item.timestamp)}
          </span>
          {item.mode === "prompt" && (
            <span className="text-xs bg-purple-100 text-purple-600 px-2 py-0.5 rounded-full">
              Prompt
            </span>
          )}
          {item.enhanced_text && item.mode !== "prompt" && (
            <span className="text-xs bg-blue-100 text-blue-600 px-2 py-0.5 rounded-full">
              AI Enhanced
            </span>
          )}
        </div>
        <button
          onClick={handleCopy}
          className="p-2 text-gray-400 hover:text-gray-600 hover:bg-gray-100 rounded-lg transition-colors"
          title="Copy to clipboard"
        >
          <svg
            className="w-4 h-4"
            fill="none"
            stroke="currentColor"
            viewBox="0 0 24 24"
          >
            <path
              strokeLinecap="round"
              strokeLinejoin="round"
              strokeWidth={2}
              d="M8 16H6a2 2 0 01-2-2V6a2 2 0 012-2h8a2 2 0 012 2v2m-6 12h8a2 2 0 002-2v-8a2 2 0 00-2-2h-8a2 2 0 00-2 2v8a2 2 0 002 2z"
            />
          </svg>
        </button>
      </div>
      <p className="text-gray-700 leading-relaxed">
        {item.enhanced_text || item.text}
      </p>
      {item.enhanced_text && (
        <details className="mt-3">
          <summary className="text-sm text-gray-400 cursor-pointer hover:text-gray-600">
            Show original
          </summary>
          <p className="mt-2 text-sm text-gray-500 italic pl-4 border-l-2 border-gray-200">
            {item.text}
          </p>
        </details>
      )}
    </div>
  );
});

function History({ history, onBack: _onBack }: Props) {
  return (
    <div className="max-w-2xl mx-auto">
      <div className="mb-6">
        <h1 className="text-2xl font-semibold text-gray-900">History</h1>
        <p className="text-gray-500 mt-1">Your recent transcriptions</p>
      </div>

      {history.length === 0 ? (
        <div className="bg-white rounded-2xl p-12 shadow-sm text-center">
          <div className="w-16 h-16 bg-gray-100 rounded-2xl flex items-center justify-center mx-auto mb-4">
            <svg
              className="w-8 h-8 text-gray-400"
              fill="none"
              stroke="currentColor"
              viewBox="0 0 24 24"
            >
              <path
                strokeLinecap="round"
                strokeLinejoin="round"
                strokeWidth={1.5}
                d="M19 11a7 7 0 01-7 7m0 0a7 7 0 01-7-7m7 7v4m0 0H8m4 0h4m-4-8a3 3 0 01-3-3V5a3 3 0 116 0v6a3 3 0 01-3 3z"
              />
            </svg>
          </div>
          <h3 className="text-lg font-medium text-gray-900 mb-2">No transcriptions yet</h3>
          <p className="text-gray-500">
            Start recording to see your transcription history here.
          </p>
        </div>
      ) : (
        <div className="space-y-3">
          {history.map((item) => (
            <HistoryItem key={item.timestamp} item={item} />
          ))}
        </div>
      )}
    </div>
  );
}

export default memo(History);
