import '@testing-library/jest-dom';
import { vi, afterEach } from 'vitest';
import { cleanup } from '@testing-library/react';

// Cleanup after each test
afterEach(() => {
  cleanup();
});

// Suppress expected console output during tests to reduce noise
const originalConsoleError = console.error;
const originalConsoleLog = console.log;

console.error = (...args) => {
  const message = args[0]?.toString() || '';
  // Suppress known test-environment errors
  if (
    message.includes('Rendered fewer hooks than expected') ||
    message.includes('Transcription info not available') ||
    message.includes('Download failed:')
  ) {
    return;
  }
  originalConsoleError.apply(console, args);
};

console.log = (...args) => {
  const message = args[0]?.toString() || '';
  // Suppress debug messages during tests
  if (
    message.includes('[DEBUG]') ||
    message.includes('Transcription info not available')
  ) {
    return;
  }
  originalConsoleLog.apply(console, args);
};

// Mock Tauri APIs
vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn(),
}));

vi.mock('@tauri-apps/api/event', () => ({
  listen: vi.fn(() => Promise.resolve(() => {})),
  emit: vi.fn(),
}));

// Mock localStorage
const localStorageMock = {
  getItem: vi.fn(),
  setItem: vi.fn(),
  removeItem: vi.fn(),
  clear: vi.fn(),
};
global.localStorage = localStorageMock as unknown as Storage;

// Mock clipboard API
Object.defineProperty(navigator, 'clipboard', {
  value: {
    writeText: vi.fn(() => Promise.resolve()),
    readText: vi.fn(() => Promise.resolve('')),
  },
  writable: true,
});
