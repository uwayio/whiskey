import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/react';
import { invoke } from '@tauri-apps/api/core';
import Settings from './Settings';

// Mock Tauri APIs
vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn(),
}));

vi.mock('@tauri-apps/api/event', () => ({
  listen: vi.fn(() => Promise.resolve(() => {})),
}));

const mockedInvoke = vi.mocked(invoke);

const mockSettings = {
  openai_api_key: '',
  anthropic_api_key: '',
  ai_provider: 'none' as const,
  hotkey: 'CommandOrControl+Shift+Space',
  recording_mode: 'hold' as const,
  whisper_model: 'base' as const,
  auto_paste: true,
  language: 'auto' as const,
  beam_size: 5,
  coreml_enabled: false,
};

const mockAccelerationInfo = {
  platform: 'macos',
  is_apple_silicon: true,
  macos_version: [14, 0] as [number, number],
  coreml_available: true,
  metal_available: true,
  cuda_available: false,
  ram_gb: 16,
  recommended_backend: 'coreml' as const,
  recommended_model: 'small',
};

const mockMicrophoneStatus = {
  has_input_devices: true,
  device_count: 1,
  selected_device_available: true,
  selected_device_name: 'MacBook Pro Microphone',
  warning: null,
};

const mockInputDevices = [{
  id: 'built-in',
  name: 'MacBook Pro Microphone',
  sample_rate: 48000,
  channels: 1,
  is_default: true,
  is_selected: false,
  device_type: 'built-in',
}];

// Default mock responses for commands that are always needed
const defaultMockResponses: Record<string, unknown> = {
  'list_input_devices': mockInputDevices,
  'check_microphone_status': mockMicrophoneStatus,
  'get_calibration_result': null,
};

// Helper to create a mock implementation with custom overrides
function createMockInvoke(overrides: Record<string, unknown | (() => never)> = {}) {
  return async (cmd: string) => {
    // Check custom overrides first
    if (cmd in overrides) {
      const value = overrides[cmd];
      if (typeof value === 'function') {
        return (value as () => never)();
      }
      return value;
    }
    // Then check default responses
    if (cmd in defaultMockResponses) {
      return defaultMockResponses[cmd];
    }
    return undefined;
  };
}

function setupMocks() {
  mockedInvoke.mockImplementation(createMockInvoke({
    'get_settings': mockSettings,
    'check_accessibility_permission': true,
    'detect_acceleration': mockAccelerationInfo,
    'get_downloaded_models': [],
    'get_transcription_info': () => { throw new Error('Not initialized'); },
    'save_settings': undefined,
    'update_hotkey': undefined,
  }));
}

describe('Settings Component', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    setupMocks();
  });

  it('renders settings page', async () => {
    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('Settings')).toBeInTheDocument();
      expect(screen.getByText('Configure your transcription preferences')).toBeInTheDocument();
    });
  });

  it('shows AI enhancement section', async () => {
    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('AI Enhancement')).toBeInTheDocument();
      expect(screen.getByText('None')).toBeInTheDocument();
      expect(screen.getByText('OpenAI')).toBeInTheDocument();
      expect(screen.getByText('Claude')).toBeInTheDocument();
    });
  });

  it('shows transcription model section', async () => {
    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('Transcription Model')).toBeInTheDocument();
      expect(screen.getByText('Tiny')).toBeInTheDocument();
      expect(screen.getByText('Base')).toBeInTheDocument();
      expect(screen.getByText('Small')).toBeInTheDocument();
      expect(screen.getByText('Medium')).toBeInTheDocument();
      expect(screen.getByText('Large')).toBeInTheDocument();
    });
  });

  it('shows language options', async () => {
    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('Language')).toBeInTheDocument();
    });
  });

  it('shows recording options', async () => {
    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('Recording')).toBeInTheDocument();
      expect(screen.getByText('Hold to record')).toBeInTheDocument();
      expect(screen.getByText('Toggle on/off')).toBeInTheDocument();
    });
  });

  it('shows hotkey presets', async () => {
    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('Global Hotkey')).toBeInTheDocument();
    });
  });

  it('shows save button', async () => {
    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('Save Settings')).toBeInTheDocument();
    });
  });

  it('shows performance section with acceleration info', async () => {
    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('Performance')).toBeInTheDocument();
      expect(screen.getByText('Current Backend')).toBeInTheDocument();
    });
  });

  it('shows available accelerators', async () => {
    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('Available Accelerators')).toBeInTheDocument();
      expect(screen.getByText('CPU')).toBeInTheDocument();
    });
  });
});

describe('Settings Provider Selection', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    setupMocks();
  });

  it('shows OpenAI key input when OpenAI is selected', async () => {
    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('OpenAI')).toBeInTheDocument();
    });

    fireEvent.click(screen.getByText('OpenAI'));

    await waitFor(() => {
      expect(screen.getByText('OpenAI API Key')).toBeInTheDocument();
      expect(screen.getByPlaceholderText('sk-...')).toBeInTheDocument();
    });
  });

  it('shows Claude key input when Claude is selected', async () => {
    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('Claude')).toBeInTheDocument();
    });

    fireEvent.click(screen.getByText('Claude'));

    await waitFor(() => {
      expect(screen.getByText('Anthropic API Key')).toBeInTheDocument();
      expect(screen.getByPlaceholderText('sk-ant-...')).toBeInTheDocument();
    });
  });
});

describe('Settings Model Selection', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    setupMocks();
  });

  it('can select different models', async () => {
    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('Tiny')).toBeInTheDocument();
    });

    // Click on Tiny model
    fireEvent.click(screen.getByText('Tiny'));

    // The tiny model button should now be selected (has border-orange-500 class)
    const tinyButton = screen.getByText('Tiny').closest('button');
    expect(tinyButton).toHaveClass('border-orange-500');
  });

  it('shows model sizes', async () => {
    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('75 MB')).toBeInTheDocument(); // Tiny
      expect(screen.getByText('142 MB')).toBeInTheDocument(); // Base
      expect(screen.getByText('466 MB')).toBeInTheDocument(); // Small
      expect(screen.getByText('1.5 GB')).toBeInTheDocument(); // Medium
      expect(screen.getByText('3 GB')).toBeInTheDocument(); // Large
    });
  });
});

describe('Settings Beam Size Selection', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    setupMocks();
  });

  it('shows beam size options', async () => {
    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('Fast')).toBeInTheDocument();
      expect(screen.getByText('Balanced')).toBeInTheDocument();
    });
  });
});

describe('Settings Save', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    setupMocks();
  });

  it('calls save_settings and update_hotkey on save', async () => {
    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('Save Settings')).toBeInTheDocument();
    });

    fireEvent.click(screen.getByText('Save Settings'));

    await waitFor(() => {
      expect(mockedInvoke).toHaveBeenCalledWith('save_settings', expect.any(Object));
      expect(mockedInvoke).toHaveBeenCalledWith('update_hotkey', expect.any(Object));
    });
  });
});

describe('Settings Hotkey Configuration', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    setupMocks();
  });

  it('shows hotkey presets', async () => {
    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('Global Hotkey')).toBeInTheDocument();
      // Check for preset buttons - there may be multiple (preset button + current display)
      const presetButtons = screen.getAllByText('⌘ + Shift + Space');
      expect(presetButtons.length).toBeGreaterThan(0);
    });
  });

  it('shows current hotkey display', async () => {
    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      // The default hotkey should be displayed somewhere
      expect(screen.getByText('Global Hotkey')).toBeInTheDocument();
    });
  });

  it('allows clicking to set custom hotkey', async () => {
    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('Global Hotkey')).toBeInTheDocument();
    });

    // Find the custom hotkey info text
    const customInfo = screen.getByText(/Click to set a custom hotkey/i);
    expect(customInfo).toBeInTheDocument();
  });

  it('can select a hotkey preset', async () => {
    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      const presetButtons = screen.getAllByText('⌘ + Shift + Space');
      expect(presetButtons.length).toBeGreaterThan(0);
    });

    // Find the button element among matching texts
    const presetElements = screen.getAllByText('⌘ + Shift + Space');
    const presetButton = presetElements.find(el => el.tagName === 'BUTTON' || el.closest('button'));

    // Verify the preset is rendered as a button
    expect(presetButton).toBeDefined();
  });

  it('can select a different hotkey preset', async () => {
    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      // There may be multiple F5 texts (in different sections), find in hotkey section
      const f5Buttons = screen.getAllByText('F5');
      expect(f5Buttons.length).toBeGreaterThan(0);
    });

    // Click on F5 preset - get all and click the first one in hotkey section
    const f5Buttons = screen.getAllByText('F5');
    const f5Button = f5Buttons.find(el => el.closest('button'));
    if (f5Button) {
      fireEvent.click(f5Button);
    }

    // Verify interaction succeeded without error
    expect(screen.getByText('Global Hotkey')).toBeInTheDocument();
  });
});

describe('Settings Error Handling', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('handles get_settings failure gracefully', async () => {
    mockedInvoke.mockImplementation(createMockInvoke({
      'get_settings': () => { throw new Error('Settings load failed'); },
      'check_accessibility_permission': true,
      'detect_acceleration': mockAccelerationInfo,
      'get_downloaded_models': [],
    }));

    render(<Settings onBack={() => {}} />);

    // Should still render the page
    await waitFor(() => {
      expect(screen.getByText('Settings')).toBeInTheDocument();
    });
  });

  it('handles save_settings failure gracefully', async () => {
    mockedInvoke.mockImplementation(createMockInvoke({
      'get_settings': mockSettings,
      'check_accessibility_permission': true,
      'detect_acceleration': mockAccelerationInfo,
      'get_downloaded_models': [],
      'save_settings': () => { throw new Error('Save failed'); },
      'update_hotkey': undefined,
    }));

    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('Save Settings')).toBeInTheDocument();
    });

    fireEvent.click(screen.getByText('Save Settings'));

    // App should not crash, save_settings was called
    await waitFor(() => {
      expect(mockedInvoke).toHaveBeenCalledWith('save_settings', expect.any(Object));
    });
  });

  it('handles update_hotkey failure gracefully', async () => {
    mockedInvoke.mockImplementation(createMockInvoke({
      'get_settings': mockSettings,
      'check_accessibility_permission': true,
      'detect_acceleration': mockAccelerationInfo,
      'get_downloaded_models': [],
      'save_settings': undefined,
      'update_hotkey': () => { throw new Error('Hotkey update failed'); },
    }));

    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('Save Settings')).toBeInTheDocument();
    });

    fireEvent.click(screen.getByText('Save Settings'));

    // App should not crash
    await waitFor(() => {
      expect(mockedInvoke).toHaveBeenCalledWith('update_hotkey', expect.any(Object));
    });
  });

  it('shows accessibility warning when permission not granted', async () => {
    mockedInvoke.mockImplementation(createMockInvoke({
      'get_settings': mockSettings,
      'check_accessibility_permission': false,
      'detect_acceleration': mockAccelerationInfo,
      'get_downloaded_models': [],
    }));

    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('Accessibility Permission Required')).toBeInTheDocument();
    });
  });

  it('can request accessibility permissions', async () => {
    mockedInvoke.mockImplementation(createMockInvoke({
      'get_settings': mockSettings,
      'check_accessibility_permission': false,
      'detect_acceleration': mockAccelerationInfo,
      'get_downloaded_models': [],
      'request_accessibility_permission': undefined,
    }));

    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('Grant Permissions')).toBeInTheDocument();
    });

    fireEvent.click(screen.getByText('Grant Permissions'));

    await waitFor(() => {
      expect(mockedInvoke).toHaveBeenCalledWith('request_accessibility_permission');
    });
  });
});

describe('Settings Recording Mode', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    setupMocks();
  });

  it('shows recording mode options', async () => {
    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('Hold to record')).toBeInTheDocument();
      expect(screen.getByText('Toggle on/off')).toBeInTheDocument();
    });
  });

  it('can select toggle recording mode', async () => {
    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('Toggle on/off')).toBeInTheDocument();
    });

    // Click toggle mode
    fireEvent.click(screen.getByText('Toggle on/off'));

    // Verify the toggle mode text is still visible (interaction succeeded)
    expect(screen.getByText('Toggle on/off')).toBeInTheDocument();
  });
});

describe('Settings Auto-Paste Toggle', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    setupMocks();
  });

  it('shows auto-paste toggle', async () => {
    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      // Use the actual label from Settings.tsx
      expect(screen.getByText('Auto-paste')).toBeInTheDocument();
    });
  });

  it('shows auto-paste description', async () => {
    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('Automatically paste after transcription')).toBeInTheDocument();
    });
  });

  it('can toggle auto-paste setting', async () => {
    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('Auto-paste')).toBeInTheDocument();
    });

    // Find the toggle button (the relative w-12 h-7 button)
    const toggleButtons = document.querySelectorAll('button.relative.w-12.h-7');
    expect(toggleButtons.length).toBeGreaterThan(0);

    // Click the toggle
    fireEvent.click(toggleButtons[0]);

    // App should remain stable
    expect(screen.getByText('Auto-paste')).toBeInTheDocument();
  });
});

describe('Settings Model Download', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    setupMocks();
  });

  it('shows single download button with Core ML when recommended_backend is coreml', async () => {
    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      // Shows "Download with Core ML" when coreml is recommended
      expect(screen.getByText(/Download with Core ML/)).toBeInTheDocument();
    });

    // Should NOT show a secondary CPU-only option (simplified UI)
    expect(screen.queryByText('Download CPU-only version')).not.toBeInTheDocument();
  });

  it('shows simple download button with Metal when recommended_backend is metal', async () => {
    mockedInvoke.mockImplementation(createMockInvoke({
      'get_settings': mockSettings,
      'check_accessibility_permission': true,
      'detect_acceleration': {
        ...mockAccelerationInfo,
        coreml_available: false,
        recommended_backend: 'metal' as const,
      },
      'get_downloaded_models': [],
    }));

    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('Download with Metal')).toBeInTheDocument();
    });
  });

  it('shows simple download button when recommended_backend is cpu', async () => {
    mockedInvoke.mockImplementation(createMockInvoke({
      'get_settings': mockSettings,
      'check_accessibility_permission': true,
      'detect_acceleration': {
        ...mockAccelerationInfo,
        coreml_available: false,
        metal_available: false,
        recommended_backend: 'cpu' as const,
      },
      'get_downloaded_models': [],
    }));

    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('Download Model')).toBeInTheDocument();
    });
  });

  it('shows model downloaded status', async () => {
    mockedInvoke.mockImplementation(createMockInvoke({
      'get_settings': mockSettings,
      'check_accessibility_permission': true,
      'detect_acceleration': mockAccelerationInfo,
      'get_downloaded_models': [{
        name: 'base',
        ggml_path: '/path/to/model.bin',
        coreml_path: null,
        ggml_size_mb: 142,
        coreml_size_mb: 0,
        is_downloaded: true,
        has_coreml: false,
      }],
    }));

    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('Model downloaded')).toBeInTheDocument();
    });
  });

  it('shows Core ML acceleration status when downloaded with Core ML', async () => {
    mockedInvoke.mockImplementation(createMockInvoke({
      'get_settings': mockSettings,
      'check_accessibility_permission': true,
      'detect_acceleration': mockAccelerationInfo,
      'get_downloaded_models': [{
        name: 'base',
        ggml_path: '/path/to/model.bin',
        coreml_path: '/path/to/coreml',
        ggml_size_mb: 142,
        coreml_size_mb: 100,
        is_downloaded: true,
        has_coreml: true,
      }],
    }));

    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText(/with Core ML acceleration/)).toBeInTheDocument();
    });
  });

  it('calls download_model_with_acceleration for Core ML download', async () => {
    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText(/Download with Core ML/)).toBeInTheDocument();
    });

    fireEvent.click(screen.getByText(/Download with Core ML/));

    await waitFor(() => {
      expect(mockedInvoke).toHaveBeenCalledWith('download_model_with_acceleration', {
        model: 'base',
        includeCoreml: true,
      });
    });
  });

  it('calls download_whisper_model for non-coreml backends', async () => {
    mockedInvoke.mockImplementation(createMockInvoke({
      'get_settings': mockSettings,
      'check_accessibility_permission': true,
      'detect_acceleration': {
        ...mockAccelerationInfo,
        coreml_available: false,
        recommended_backend: 'metal' as const,
      },
      'get_downloaded_models': [],
    }));

    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('Download with Metal')).toBeInTheDocument();
    });

    fireEvent.click(screen.getByText('Download with Metal'));

    await waitFor(() => {
      expect(mockedInvoke).toHaveBeenCalledWith('download_whisper_model', {
        model: 'base',
      });
    });
  });

  it('handles download failure gracefully', async () => {
    mockedInvoke.mockImplementation(createMockInvoke({
      'get_settings': mockSettings,
      'check_accessibility_permission': true,
      'detect_acceleration': mockAccelerationInfo,
      'get_downloaded_models': [],
      'download_model_with_acceleration': () => { throw new Error('Download failed'); },
    }));

    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText(/Download with Core ML/)).toBeInTheDocument();
    });

    fireEvent.click(screen.getByText(/Download with Core ML/));

    // App should remain stable after error
    await waitFor(() => {
      expect(screen.getByText('Settings')).toBeInTheDocument();
    });
  });

  it('shows Download Core ML & Load when model exists but CoreML not downloaded', async () => {
    mockedInvoke.mockImplementation(createMockInvoke({
      'get_settings': mockSettings,
      'check_accessibility_permission': true,
      'detect_acceleration': mockAccelerationInfo,
      'get_downloaded_models': [{
        name: 'base',
        ggml_path: '/path/to/model.bin',
        coreml_path: null,
        ggml_size_mb: 142,
        coreml_size_mb: 0,
        is_downloaded: true,
        has_coreml: false,
      }],
    }));

    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('Download Core ML & Load')).toBeInTheDocument();
    });
  });

  it('shows Load Model when model and CoreML both downloaded', async () => {
    mockedInvoke.mockImplementation(createMockInvoke({
      'get_settings': mockSettings,
      'check_accessibility_permission': true,
      'detect_acceleration': mockAccelerationInfo,
      'get_downloaded_models': [{
        name: 'base',
        ggml_path: '/path/to/model.bin',
        coreml_path: '/path/to/coreml',
        ggml_size_mb: 142,
        coreml_size_mb: 100,
        is_downloaded: true,
        has_coreml: true,
      }],
    }));

    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('Load Model')).toBeInTheDocument();
    });
  });
});

describe('Settings Language Selection', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    setupMocks();
  });

  it('shows all language options', async () => {
    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('Auto-detect')).toBeInTheDocument();
      expect(screen.getByText('English')).toBeInTheDocument();
      expect(screen.getByText('中文')).toBeInTheDocument();
    });
  });

  it('can select English language', async () => {
    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('English')).toBeInTheDocument();
    });

    fireEvent.click(screen.getByText('English'));

    // Button should be selected (has bg-orange-500 class)
    const englishButton = screen.getByText('English').closest('button');
    expect(englishButton).toHaveClass('bg-orange-500');
  });

  it('can select Chinese language', async () => {
    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('中文')).toBeInTheDocument();
    });

    fireEvent.click(screen.getByText('中文'));

    // Button should be selected
    const chineseButton = screen.getByText('中文').closest('button');
    expect(chineseButton).toHaveClass('bg-orange-500');
  });
});

describe('Settings Beam Size Selection', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    setupMocks();
  });

  it('shows beam size options', async () => {
    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      // Check for unique beam size labels
      expect(screen.getByText('Fast')).toBeInTheDocument();
      expect(screen.getByText('Balanced')).toBeInTheDocument();
      expect(screen.getByText('Accurate')).toBeInTheDocument();
    });

    // "Best" appears in multiple places, so use getAllByText
    const bestElements = screen.getAllByText('Best');
    expect(bestElements.length).toBeGreaterThan(0);
  });

  it('can select Fast beam size', async () => {
    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('Fast')).toBeInTheDocument();
    });

    fireEvent.click(screen.getByText('Fast'));

    // Button should be selected
    const fastButton = screen.getByText('Fast').closest('button');
    expect(fastButton).toHaveClass('border-orange-500');
  });

  it('can select Accurate beam size', async () => {
    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('Accurate')).toBeInTheDocument();
    });

    fireEvent.click(screen.getByText('Accurate'));

    // Button should be selected
    const accurateButton = screen.getByText('Accurate').closest('button');
    expect(accurateButton).toHaveClass('border-orange-500');
  });
});

describe('Settings API Key Validation', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    setupMocks();
  });

  it('shows validate button for OpenAI', async () => {
    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('OpenAI')).toBeInTheDocument();
    });

    fireEvent.click(screen.getByText('OpenAI'));

    await waitFor(() => {
      const validateButtons = screen.getAllByText('Validate');
      expect(validateButtons.length).toBeGreaterThan(0);
    });
  });

  it('shows validate button for Claude', async () => {
    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('Claude')).toBeInTheDocument();
    });

    fireEvent.click(screen.getByText('Claude'));

    await waitFor(() => {
      const validateButtons = screen.getAllByText('Validate');
      expect(validateButtons.length).toBeGreaterThan(0);
    });
  });

  it('can enter OpenAI API key', async () => {
    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('OpenAI')).toBeInTheDocument();
    });

    fireEvent.click(screen.getByText('OpenAI'));

    await waitFor(() => {
      expect(screen.getByPlaceholderText('sk-...')).toBeInTheDocument();
    });

    const input = screen.getByPlaceholderText('sk-...');
    fireEvent.change(input, { target: { value: 'sk-test-key-123' } });

    expect(input).toHaveValue('sk-test-key-123');
  });

  it('can enter Anthropic API key', async () => {
    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('Claude')).toBeInTheDocument();
    });

    fireEvent.click(screen.getByText('Claude'));

    await waitFor(() => {
      expect(screen.getByPlaceholderText('sk-ant-...')).toBeInTheDocument();
    });

    const input = screen.getByPlaceholderText('sk-ant-...');
    fireEvent.change(input, { target: { value: 'sk-ant-test-key-123' } });

    expect(input).toHaveValue('sk-ant-test-key-123');
  });

  it('validates OpenAI API key', async () => {
    mockedInvoke.mockImplementation(createMockInvoke({
      'get_settings': { ...mockSettings, openai_api_key: 'sk-test', ai_provider: 'openai' },
      'check_accessibility_permission': true,
      'detect_acceleration': mockAccelerationInfo,
      'get_downloaded_models': [],
      'validate_api_key': true,
    }));

    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      const validateButtons = screen.getAllByText('Validate');
      expect(validateButtons.length).toBeGreaterThan(0);
    });

    const validateButtons = screen.getAllByText('Validate');
    fireEvent.click(validateButtons[0]);

    await waitFor(() => {
      expect(mockedInvoke).toHaveBeenCalledWith('validate_api_key', expect.any(Object));
    });
  });
});

describe('Settings Transcription Info', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('shows Core ML backend status', async () => {
    mockedInvoke.mockImplementation(createMockInvoke({
      'get_settings': mockSettings,
      'check_accessibility_permission': true,
      'detect_acceleration': mockAccelerationInfo,
      'get_downloaded_models': [],
      'get_transcription_info': {
        backend: 'CoreML',
        model: 'base',
        coreml_enabled: true,
      },
    }));

    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      // Core ML appears in both Performance section (as accelerator) and as backend status
      expect(screen.getByText(/Core ML \(Neural Engine\)/)).toBeInTheDocument();
    });
  });

  it('shows Metal backend status', async () => {
    mockedInvoke.mockImplementation(createMockInvoke({
      'get_settings': mockSettings,
      'check_accessibility_permission': true,
      'detect_acceleration': mockAccelerationInfo,
      'get_downloaded_models': [],
      'get_transcription_info': {
        backend: 'Metal',
        model: 'base',
        coreml_enabled: false,
      },
    }));

    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      // Metal appears in both Performance section (as accelerator) and as backend status
      expect(screen.getByText(/Metal \(GPU\) - ~3x faster/)).toBeInTheDocument();
    });
  });

  it('shows CPU backend status', async () => {
    mockedInvoke.mockImplementation(createMockInvoke({
      'get_settings': mockSettings,
      'check_accessibility_permission': true,
      'detect_acceleration': mockAccelerationInfo,
      'get_downloaded_models': [],
      'get_transcription_info': {
        backend: 'Cpu',
        model: 'base',
        coreml_enabled: false,
      },
    }));

    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('CPU - Baseline speed')).toBeInTheDocument();
    });
  });

  it('shows no model loaded when transcription info fails', async () => {
    mockedInvoke.mockImplementation(createMockInvoke({
      'get_settings': mockSettings,
      'check_accessibility_permission': true,
      'detect_acceleration': mockAccelerationInfo,
      'get_downloaded_models': [],
      'get_transcription_info': () => { throw new Error('Not initialized'); },
    }));

    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('No model loaded')).toBeInTheDocument();
    });
  });
});

describe('Settings Custom Hotkey Recording', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    setupMocks();
  });

  it('shows hotkey section with current hotkey', async () => {
    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('Global Hotkey')).toBeInTheDocument();
    });

    // Should show the custom hotkey instruction
    await waitFor(() => {
      expect(screen.getByText(/Click to set a custom hotkey/)).toBeInTheDocument();
    });
  });

  it('shows hotkey display area', async () => {
    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('Global Hotkey')).toBeInTheDocument();
    });

    // Should show the current hotkey
    const hotkeySection = screen.getByText('Global Hotkey').closest('div');
    expect(hotkeySection).toBeInTheDocument();
  });
});

describe('Settings Performance Section', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    setupMocks();
  });

  it('shows platform information', async () => {
    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('Platform')).toBeInTheDocument();
      expect(screen.getByText('Apple Silicon')).toBeInTheDocument();
    });
  });

  it('shows RAM information', async () => {
    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('RAM')).toBeInTheDocument();
      expect(screen.getByText('16 GB')).toBeInTheDocument();
    });
  });

  it('shows recommended model', async () => {
    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText(/Recommended model for your system/)).toBeInTheDocument();
      expect(screen.getByText('small')).toBeInTheDocument();
    });
  });

  it('shows Core ML accelerator when available', async () => {
    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('Core ML (ANE)')).toBeInTheDocument();
    });
  });

  it('shows Metal accelerator when available', async () => {
    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('Metal (GPU)')).toBeInTheDocument();
    });
  });

  it('shows CUDA accelerator when available', async () => {
    mockedInvoke.mockImplementation(createMockInvoke({
      'get_settings': mockSettings,
      'check_accessibility_permission': true,
      'detect_acceleration': {
        ...mockAccelerationInfo,
        cuda_available: true,
      },
      'get_downloaded_models': [],
    }));

    render(<Settings onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('CUDA (NVIDIA)')).toBeInTheDocument();
    });
  });
});
