import { vi } from 'vitest';

// Default mock settings
export const mockSettings = {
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

// Mock acceleration info
export const mockAccelerationInfo = {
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

// Mock model info
export const mockModelInfo = {
  name: 'base',
  ggml_path: '/path/to/model.bin',
  coreml_path: null,
  ggml_size_mb: 142,
  coreml_size_mb: 0,
  is_downloaded: true,
  has_coreml: false,
};

// Mock transcription info
export const mockTranscriptionInfo = {
  backend: 'Metal',
  model: 'base',
  coreml_enabled: false,
};

// Mock transcription result
export const mockTranscriptionResult = {
  text: 'Hello, this is a test transcription.',
  enhanced_text: 'Hello, this is a test transcription.',
  mode: 'transcribe' as const,
  timestamp: Date.now(),
};

// Setup invoke mock with default responses
export async function setupInvokeMock() {
  const { invoke } = vi.mocked(await import('@tauri-apps/api/core'));

  invoke.mockImplementation(async (cmd: string, _args?: unknown) => {
    switch (cmd) {
      case 'is_configured':
        return true;
      case 'get_settings':
        return mockSettings;
      case 'save_settings':
        return undefined;
      case 'check_accessibility_permission':
        return true;
      case 'detect_acceleration':
        return mockAccelerationInfo;
      case 'get_downloaded_models':
        return [mockModelInfo];
      case 'get_transcription_info':
        return mockTranscriptionInfo;
      case 'start_recording':
        return undefined;
      case 'stop_recording':
        return undefined;
      case 'test_transcription':
        return undefined;
      case 'validate_api_key':
        return true;
      default:
        console.warn(`Unhandled invoke command: ${cmd}`);
        return undefined;
    }
  });

  return invoke;
}
