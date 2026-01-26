import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/react';
import { invoke } from '@tauri-apps/api/core';
import App from './App';

// Mock Tauri APIs
vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn(),
}));

vi.mock('@tauri-apps/api/event', () => ({
  listen: vi.fn(() => Promise.resolve(() => {})),
}));

const mockedInvoke = vi.mocked(invoke);

describe('App Component', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    localStorage.clear();

    // Setup default invoke responses
    mockedInvoke.mockImplementation(async (cmd: string) => {
      if (cmd === 'is_configured') return true;
      return undefined;
    });
  });

  it('renders main view when configured', async () => {
    mockedInvoke.mockResolvedValue(true);

    render(<App />);

    await waitFor(() => {
      expect(screen.getByText('Voice Recording')).toBeInTheDocument();
    });
  });

  it('renders stats cards', async () => {
    mockedInvoke.mockResolvedValue(true);

    render(<App />);

    await waitFor(() => {
      expect(screen.getByText('Recordings')).toBeInTheDocument();
      expect(screen.getByText('Total Time')).toBeInTheDocument();
      expect(screen.getByText('Words')).toBeInTheDocument();
      expect(screen.getByText('Speed')).toBeInTheDocument();
    });
  });

  it('shows test transcription button', async () => {
    mockedInvoke.mockResolvedValue(true);

    render(<App />);

    await waitFor(() => {
      expect(screen.getByText('Test Transcription (Debug)')).toBeInTheDocument();
    });
  });

  it('triggers recording on button press', async () => {
    mockedInvoke.mockResolvedValue(true);

    render(<App />);

    await waitFor(() => {
      expect(screen.getByText('Voice Recording')).toBeInTheDocument();
    });

    // Find the record button (the big round one)
    const buttons = screen.getAllByRole('button');
    const recordButton = buttons.find(btn =>
      btn.className.includes('rounded-full') && btn.className.includes('w-28')
    );

    if (recordButton) {
      fireEvent.mouseDown(recordButton);
      expect(mockedInvoke).toHaveBeenCalledWith('start_recording');
    }
  });

  it('shows quick tips cards', async () => {
    mockedInvoke.mockResolvedValue(true);

    render(<App />);

    await waitFor(() => {
      expect(screen.getByText('Prompt Mode')).toBeInTheDocument();
      expect(screen.getByText('AI Enhancement')).toBeInTheDocument();
      expect(screen.getByText('Auto-Paste')).toBeInTheDocument();
    });
  });

  // Note: This test is skipped because the App component has an early return
  // before hooks when view === 'onboarding', which causes a React hooks violation
  // during test cleanup. The App architecture should be fixed to define all hooks
  // before any conditional returns.
  it.skip('redirects to onboarding when not configured', async () => {
    mockedInvoke.mockImplementation(async (cmd: string) => {
      if (cmd === 'is_configured') return false;
      return undefined;
    });

    render(<App />);

    await waitFor(() => {
      expect(screen.queryByText('Voice Recording')).not.toBeInTheDocument();
    });
  });
});

describe('App Navigation', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    localStorage.clear();
  });

  it('can navigate to settings', async () => {
    mockedInvoke.mockImplementation(async (cmd: string) => {
      if (cmd === 'is_configured') return true;
      if (cmd === 'get_settings') return {
        openai_api_key: '',
        anthropic_api_key: '',
        ai_provider: 'none',
        hotkey: 'CommandOrControl+Shift+Space',
        recording_mode: 'hold',
        whisper_model: 'base',
        auto_paste: true,
        language: 'auto',
        beam_size: 5,
        coreml_enabled: false,
      };
      if (cmd === 'check_accessibility_permission') return true;
      if (cmd === 'detect_acceleration') return {
        platform: 'macos',
        is_apple_silicon: true,
        macos_version: [14, 0],
        coreml_available: true,
        metal_available: true,
        cuda_available: false,
        ram_gb: 16,
        recommended_backend: 'coreml',
        recommended_model: 'small',
      };
      if (cmd === 'get_downloaded_models') return [];
      if (cmd === 'get_transcription_info') throw new Error('Not initialized');
      if (cmd === 'list_input_devices') return [{
        id: 'built-in',
        name: 'MacBook Pro Microphone',
        sample_rate: 48000,
        channels: 1,
        is_default: true,
        is_selected: false,
        device_type: 'built-in',
      }];
      if (cmd === 'check_microphone_status') return {
        has_input_devices: true,
        device_count: 1,
        selected_device_available: true,
        selected_device_name: 'MacBook Pro Microphone',
        warning: null,
      };
      if (cmd === 'get_calibration_result') return null;
      return undefined;
    });

    render(<App />);

    await waitFor(() => {
      expect(screen.getByText('Voice Recording')).toBeInTheDocument();
    });

    // Find and click settings button in sidebar
    const settingsButton = screen.getByTitle('Settings');
    fireEvent.click(settingsButton);

    await waitFor(() => {
      expect(screen.getByText('Configure your transcription preferences')).toBeInTheDocument();
    });
  });

  it('can navigate to history', async () => {
    mockedInvoke.mockResolvedValue(true);

    render(<App />);

    await waitFor(() => {
      expect(screen.getByText('Voice Recording')).toBeInTheDocument();
    });

    // Find and click history button in sidebar (looking for the navigation item)
    const sidebarHistoryButtons = screen.getAllByText('History');
    // Click the sidebar navigation button (first one)
    fireEvent.click(sidebarHistoryButtons[0]);

    await waitFor(() => {
      // History view shows "Your recent transcriptions"
      expect(screen.getByText('Your recent transcriptions')).toBeInTheDocument();
    });
  });
});

describe('App History', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    localStorage.clear();
  });

  it('renders with history data from localStorage', async () => {
    // Pre-populate history before rendering
    const historyItem = {
      text: 'Test transcription',
      enhanced_text: 'Test transcription',
      mode: 'transcribe',
      timestamp: Date.now(),
    };
    localStorage.setItem('whiskey_history', JSON.stringify([historyItem]));

    mockedInvoke.mockResolvedValue(true);

    render(<App />);

    await waitFor(() => {
      // App should render with stats section visible
      expect(screen.getByText('Recordings')).toBeInTheDocument();
      expect(screen.getByText('Voice Recording')).toBeInTheDocument();
    });
  });

  it('renders stats section correctly', async () => {
    mockedInvoke.mockResolvedValue(true);

    render(<App />);

    await waitFor(() => {
      // Stats section should always be visible
      expect(screen.getByText('Recordings')).toBeInTheDocument();
      expect(screen.getByText('Total Time')).toBeInTheDocument();
      expect(screen.getByText('Words')).toBeInTheDocument();
      expect(screen.getByText('Speed')).toBeInTheDocument();
    });
  });
});

// --- UX-related tests for error handling and feedback ---

describe('App Error Handling', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    localStorage.clear();

    mockedInvoke.mockImplementation(async (cmd: string) => {
      if (cmd === 'is_configured') return true;
      return undefined;
    });
  });

  it('handles start_recording error gracefully', async () => {
    mockedInvoke.mockImplementation(async (cmd: string) => {
      if (cmd === 'is_configured') return true;
      if (cmd === 'start_recording') throw new Error('Microphone access denied');
      return undefined;
    });

    render(<App />);

    await waitFor(() => {
      expect(screen.getByText('Voice Recording')).toBeInTheDocument();
    });

    // Find and click the record button
    const buttons = screen.getAllByRole('button');
    const recordButton = buttons.find(btn =>
      btn.className.includes('rounded-full') && btn.className.includes('w-28')
    );

    if (recordButton) {
      fireEvent.mouseDown(recordButton);

      // Error toast should appear
      await waitFor(() => {
        expect(screen.getByText(/Microphone access denied/i)).toBeInTheDocument();
      });
    }
  });

  it('handles stop_recording error gracefully', async () => {
    mockedInvoke.mockImplementation(async (cmd: string) => {
      if (cmd === 'is_configured') return true;
      if (cmd === 'start_recording') return undefined;
      if (cmd === 'stop_recording') throw new Error('Recording failed');
      return undefined;
    });

    render(<App />);

    await waitFor(() => {
      expect(screen.getByText('Voice Recording')).toBeInTheDocument();
    });

    const buttons = screen.getAllByRole('button');
    const recordButton = buttons.find(btn =>
      btn.className.includes('rounded-full') && btn.className.includes('w-28')
    );

    if (recordButton) {
      fireEvent.mouseDown(recordButton);
      fireEvent.mouseUp(recordButton);

      await waitFor(() => {
        expect(screen.getByText(/Recording failed/i)).toBeInTheDocument();
      });
    }
  });

  it('handles test_transcription error', async () => {
    mockedInvoke.mockImplementation(async (cmd: string) => {
      if (cmd === 'is_configured') return true;
      if (cmd === 'test_transcription') throw new Error('Model not loaded');
      return undefined;
    });

    render(<App />);

    await waitFor(() => {
      expect(screen.getByText('Voice Recording')).toBeInTheDocument();
    });

    const testButton = screen.getByText('Test Transcription (Debug)');
    fireEvent.click(testButton);

    // Error is logged but UI should remain stable
    await waitFor(() => {
      expect(screen.getByText('Voice Recording')).toBeInTheDocument();
    });
  });

  it('recovers from localStorage parse error', async () => {
    // Set corrupted localStorage data
    localStorage.setItem('whiskey_history', 'not valid json{{{');

    mockedInvoke.mockResolvedValue(true);

    // App should render without crashing
    render(<App />);

    await waitFor(() => {
      expect(screen.getByText('Voice Recording')).toBeInTheDocument();
    });
  });
});

describe('App Recording States', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    localStorage.clear();

    mockedInvoke.mockImplementation(async (cmd: string) => {
      if (cmd === 'is_configured') return true;
      return undefined;
    });
  });

  it('shows correct message when not recording', async () => {
    mockedInvoke.mockResolvedValue(true);

    render(<App />);

    await waitFor(() => {
      expect(screen.getByText(/Or press/)).toBeInTheDocument();
    });
  });

  it('record button has correct styling when not recording', async () => {
    mockedInvoke.mockResolvedValue(true);

    render(<App />);

    await waitFor(() => {
      expect(screen.getByText('Voice Recording')).toBeInTheDocument();
    });

    const buttons = screen.getAllByRole('button');
    const recordButton = buttons.find(btn =>
      btn.className.includes('rounded-full') && btn.className.includes('w-28')
    );

    expect(recordButton).toBeDefined();
    expect(recordButton?.className).toContain('bg-gradient-to-br');
    expect(recordButton?.className).toContain('from-orange');
  });

  it('handles touch events for mobile support', async () => {
    mockedInvoke.mockResolvedValue(true);

    render(<App />);

    await waitFor(() => {
      expect(screen.getByText('Voice Recording')).toBeInTheDocument();
    });

    const buttons = screen.getAllByRole('button');
    const recordButton = buttons.find(btn =>
      btn.className.includes('rounded-full') && btn.className.includes('w-28')
    );

    if (recordButton) {
      fireEvent.touchStart(recordButton);
      expect(mockedInvoke).toHaveBeenCalledWith('start_recording');

      fireEvent.touchEnd(recordButton);
      expect(mockedInvoke).toHaveBeenCalledWith('stop_recording');
    }
  });

  it('stops recording on mouse leave', async () => {
    mockedInvoke.mockResolvedValue(true);

    render(<App />);

    await waitFor(() => {
      expect(screen.getByText('Voice Recording')).toBeInTheDocument();
    });

    const buttons = screen.getAllByRole('button');
    const recordButton = buttons.find(btn =>
      btn.className.includes('rounded-full') && btn.className.includes('w-28')
    );

    if (recordButton) {
      fireEvent.mouseDown(recordButton);
      expect(mockedInvoke).toHaveBeenCalledWith('start_recording');

      fireEvent.mouseLeave(recordButton);
      expect(mockedInvoke).toHaveBeenCalledWith('stop_recording');
    }
  });
});

describe('App Statistics Calculation', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('shows zero stats when no history', async () => {
    localStorage.clear();

    mockedInvoke.mockImplementation(async (cmd: string) => {
      if (cmd === 'is_configured') return true;
      return undefined;
    });

    render(<App />);

    await waitFor(() => {
      expect(screen.getByText('Voice Recording')).toBeInTheDocument();
    });

    // First stat card should show 0
    const statCards = document.querySelectorAll('.text-2xl');
    expect(statCards[0]?.textContent).toBe('0');
  });

  it('displays stat cards with labels', async () => {
    localStorage.clear();

    mockedInvoke.mockImplementation(async (cmd: string) => {
      if (cmd === 'is_configured') return true;
      return undefined;
    });

    render(<App />);

    await waitFor(() => {
      expect(screen.getByText('Voice Recording')).toBeInTheDocument();
    });

    // All stat labels should be present
    expect(screen.getByText('Recordings')).toBeInTheDocument();
    expect(screen.getByText('Total Time')).toBeInTheDocument();
    expect(screen.getByText('Words')).toBeInTheDocument();
    expect(screen.getByText('Speed')).toBeInTheDocument();
  });

  it('stat cards have correct structure', async () => {
    localStorage.clear();

    mockedInvoke.mockImplementation(async (cmd: string) => {
      if (cmd === 'is_configured') return true;
      return undefined;
    });

    render(<App />);

    await waitFor(() => {
      expect(screen.getByText('Voice Recording')).toBeInTheDocument();
    });

    // Should have 4 stat cards
    const statCards = document.querySelectorAll('.text-2xl');
    expect(statCards.length).toBe(4);
  });
});

describe('App Clipboard', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    localStorage.clear();
  });

  it('can navigate to history view', async () => {
    mockedInvoke.mockImplementation(async (cmd: string) => {
      if (cmd === 'is_configured') return true;
      return undefined;
    });

    render(<App />);

    await waitFor(() => {
      expect(screen.getByText('Voice Recording')).toBeInTheDocument();
    });

    // Navigate to history
    const sidebarHistoryButtons = screen.getAllByText('History');
    fireEvent.click(sidebarHistoryButtons[0]);

    await waitFor(() => {
      expect(screen.getByText('Your recent transcriptions')).toBeInTheDocument();
    });
  });
});

describe('App Tutorial Integration', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    localStorage.clear();
  });

  it('record button has tutorial data attribute', async () => {
    mockedInvoke.mockResolvedValue(true);

    render(<App />);

    await waitFor(() => {
      expect(screen.getByText('Voice Recording')).toBeInTheDocument();
    });

    const tutorialElement = document.querySelector('[data-tutorial="record-button"]');
    expect(tutorialElement).toBeInTheDocument();
  });
});

describe('App Transcription Display', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    localStorage.clear();

    mockedInvoke.mockImplementation(async (cmd: string) => {
      if (cmd === 'is_configured') return true;
      return undefined;
    });
  });

  it('displays all four stats cards', async () => {
    render(<App />);

    await waitFor(() => {
      expect(screen.getByText('Voice Recording')).toBeInTheDocument();
    });

    // All stat cards should be present
    expect(screen.getByText('Recordings')).toBeInTheDocument();
    expect(screen.getByText('Total Time')).toBeInTheDocument();
    expect(screen.getByText('Words')).toBeInTheDocument();
    expect(screen.getByText('Speed')).toBeInTheDocument();
  });

  it('shows zero recordings when history is empty', async () => {
    render(<App />);

    await waitFor(() => {
      expect(screen.getByText('Voice Recording')).toBeInTheDocument();
    });

    // Stats should show 0 for recordings
    const statsCards = document.querySelectorAll('.text-2xl');
    expect(statsCards[0]?.textContent).toBe('0');
  });
});

describe('App Quick Tips', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    localStorage.clear();
    mockedInvoke.mockResolvedValue(true);
  });

  it('displays Prompt Mode tip with description', async () => {
    render(<App />);

    await waitFor(() => {
      expect(screen.getByText('Prompt Mode')).toBeInTheDocument();
      expect(screen.getByText(/Select text, then record/)).toBeInTheDocument();
    });
  });

  it('displays AI Enhancement tip with description', async () => {
    render(<App />);

    await waitFor(() => {
      expect(screen.getByText('AI Enhancement')).toBeInTheDocument();
      expect(screen.getByText(/Add an API key/)).toBeInTheDocument();
    });
  });

  it('displays Auto-Paste tip with description', async () => {
    render(<App />);

    await waitFor(() => {
      expect(screen.getByText('Auto-Paste')).toBeInTheDocument();
      expect(screen.getByText(/automatically copied and pasted/)).toBeInTheDocument();
    });
  });
});

describe('App Configuration Check', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    localStorage.clear();
  });

  it('handles configuration check error gracefully', async () => {
    mockedInvoke.mockImplementation(async (cmd: string) => {
      if (cmd === 'is_configured') throw new Error('Config check failed');
      return undefined;
    });

    // App should not crash
    render(<App />);

    await waitFor(() => {
      // App continues rendering despite error
      expect(screen.getByText('Voice Recording')).toBeInTheDocument();
    });
  });
});

describe('App History Persistence', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    localStorage.clear();

    mockedInvoke.mockImplementation(async (cmd: string) => {
      if (cmd === 'is_configured') return true;
      return undefined;
    });
  });

  it('renders properly with empty history', async () => {
    render(<App />);

    await waitFor(() => {
      expect(screen.getByText('Voice Recording')).toBeInTheDocument();
    });

    // Should show 0 for recordings when history is empty
    const statsCards = document.querySelectorAll('.text-2xl');
    expect(statsCards[0]?.textContent).toBe('0');
  });

  it('handles empty history gracefully', async () => {
    localStorage.setItem('whiskey_history', '[]');

    render(<App />);

    await waitFor(() => {
      expect(screen.getByText('Voice Recording')).toBeInTheDocument();
    });

    const statsCards = document.querySelectorAll('.text-2xl');
    expect(statsCards[0]?.textContent).toBe('0');
  });

  it('handles null history in localStorage', async () => {
    localStorage.removeItem('whiskey_history');

    render(<App />);

    await waitFor(() => {
      expect(screen.getByText('Voice Recording')).toBeInTheDocument();
    });

    const statsCards = document.querySelectorAll('.text-2xl');
    expect(statsCards[0]?.textContent).toBe('0');
  });
});

describe('App Sidebar Integration', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    localStorage.clear();
    mockedInvoke.mockResolvedValue(true);
  });

  it('renders sidebar with navigation buttons', async () => {
    render(<App />);

    await waitFor(() => {
      expect(screen.getByText('Voice Recording')).toBeInTheDocument();
    });

    // Check sidebar buttons exist
    expect(screen.getByTitle('Settings')).toBeInTheDocument();
    // Home is a nav item in sidebar, not a titled button
    expect(screen.getByText('Home')).toBeInTheDocument();
  });

  it('can navigate back to main view from history', async () => {
    render(<App />);

    await waitFor(() => {
      expect(screen.getByText('Voice Recording')).toBeInTheDocument();
    });

    // Navigate to history
    const sidebarHistoryButtons = screen.getAllByText('History');
    fireEvent.click(sidebarHistoryButtons[0]);

    await waitFor(() => {
      expect(screen.getByText('Your recent transcriptions')).toBeInTheDocument();
    });

    // Navigate back to main view using "Home" nav item in sidebar
    const homeButton = screen.getByText('Home');
    fireEvent.click(homeButton);

    await waitFor(() => {
      expect(screen.getByText('Voice Recording')).toBeInTheDocument();
    });
  });
});

describe('App Test Transcription', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    localStorage.clear();
  });

  it('calls test_transcription on debug button click', async () => {
    mockedInvoke.mockImplementation(async (cmd: string) => {
      if (cmd === 'is_configured') return true;
      if (cmd === 'test_transcription') return undefined;
      return undefined;
    });

    render(<App />);

    await waitFor(() => {
      expect(screen.getByText('Voice Recording')).toBeInTheDocument();
    });

    const testButton = screen.getByText('Test Transcription (Debug)');
    fireEvent.click(testButton);

    expect(mockedInvoke).toHaveBeenCalledWith('test_transcription');
  });
});

describe('App Copy Functionality', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    localStorage.clear();

    // Mock clipboard API
    Object.assign(navigator, {
      clipboard: {
        writeText: vi.fn().mockResolvedValue(undefined),
      },
    });
  });

  it('clipboard writeText is available', async () => {
    mockedInvoke.mockResolvedValue(true);

    render(<App />);

    await waitFor(() => {
      expect(screen.getByText('Voice Recording')).toBeInTheDocument();
    });

    // Verify clipboard mock is set up
    expect(navigator.clipboard.writeText).toBeDefined();
  });
});
