import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";

type IndicatorState = "listening" | "thinking" | "done" | "error";

interface StatusPayload {
  state: IndicatorState;
  message?: string;
}

export default function StatusIndicator() {
  const [state, setState] = useState<IndicatorState>("listening");
  const [message, setMessage] = useState<string>("");
  const [visible, setVisible] = useState(false);

  useEffect(() => {
    const unlisteners: Promise<() => void>[] = [];

    // Listen for state changes
    unlisteners.push(
      listen<StatusPayload>("indicator-state", (event) => {
        setState(event.payload.state);
        setMessage(event.payload.message || "");
        setVisible(true);
      })
    );

    // Listen for hide command
    unlisteners.push(
      listen("indicator-hide", () => {
        setVisible(false);
      })
    );

    // Listen for show command
    unlisteners.push(
      listen("indicator-show", () => {
        setVisible(true);
      })
    );

    return () => {
      unlisteners.forEach((unlisten) => unlisten.then((fn) => fn()));
    };
  }, []);

  const getStateContent = () => {
    switch (state) {
      case "listening":
        return (
          <>
            <span className="pulsing-dot" />
            <span className="text">{message || "Listening"}</span>
          </>
        );
      case "thinking":
        return (
          <>
            <span className="spinner" />
            <span className="text">{message || "Thinking"}</span>
          </>
        );
      case "done":
        return (
          <>
            <svg className="icon done" viewBox="0 0 24 24" fill="none" stroke="currentColor">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2.5} d="M5 13l4 4L19 7" />
            </svg>
            <span className="text">{message || "Done"}</span>
          </>
        );
      case "error":
        return (
          <>
            <svg className="icon error" viewBox="0 0 24 24" fill="none" stroke="currentColor">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2.5} d="M12 9v2m0 4h.01m-6.938 4h13.856c1.54 0 2.502-1.667 1.732-3L13.732 4c-.77-1.333-2.694-1.333-3.464 0L3.34 16c-.77 1.333.192 3 1.732 3z" />
            </svg>
            <span className="text">{message || "Error"}</span>
          </>
        );
    }
  };

  return (
    <div className={`indicator-container ${visible ? "visible" : ""}`}>
      <div className={`indicator-pill ${state}`}>
        {getStateContent()}
      </div>
      <style>{`
        * {
          margin: 0;
          padding: 0;
          box-sizing: border-box;
        }

        body {
          background: transparent;
          overflow: hidden;
          -webkit-user-select: none;
          user-select: none;
        }

        .indicator-container {
          display: flex;
          justify-content: center;
          align-items: center;
          width: 100vw;
          height: 100vh;
          opacity: 0;
          transform: scale(0.95);
          transition: opacity 250ms ease-out, transform 250ms ease-out;
          pointer-events: none;
        }

        .indicator-container.visible {
          opacity: 1;
          transform: scale(1);
        }

        .indicator-pill {
          display: flex;
          align-items: center;
          gap: 10px;
          padding: 12px 20px;
          background: rgba(28, 28, 30, 0.88);
          backdrop-filter: blur(20px);
          -webkit-backdrop-filter: blur(20px);
          border-radius: 24px;
          box-shadow: 0 4px 12px rgba(0, 0, 0, 0.3);
          color: white;
          font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
          font-size: 15px;
          font-weight: 500;
          transition: all 150ms ease;
        }

        .indicator-pill.error {
          background: rgba(220, 53, 69, 0.88);
        }

        .text {
          white-space: nowrap;
        }

        .pulsing-dot {
          width: 10px;
          height: 10px;
          background: #4ade80;
          border-radius: 50%;
          animation: pulse 800ms ease-in-out infinite;
        }

        @keyframes pulse {
          0%, 100% {
            opacity: 0.5;
            transform: scale(0.8);
          }
          50% {
            opacity: 1;
            transform: scale(1.2);
          }
        }

        .spinner {
          width: 14px;
          height: 14px;
          border: 2px solid rgba(255, 255, 255, 0.3);
          border-top-color: white;
          border-radius: 50%;
          animation: spin 1s linear infinite;
        }

        @keyframes spin {
          to {
            transform: rotate(360deg);
          }
        }

        .icon {
          width: 18px;
          height: 18px;
          flex-shrink: 0;
        }

        .icon.done {
          color: #4ade80;
        }

        .icon.error {
          color: white;
        }
      `}</style>
    </div>
  );
}
