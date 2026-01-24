import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, act } from '@testing-library/react';
import { listen } from '@tauri-apps/api/event';
import StatusIndicator from './StatusIndicator';

vi.mock('@tauri-apps/api/event', () => ({
  listen: vi.fn(),
}));

const mockedListen = vi.mocked(listen);

describe('StatusIndicator Component', () => {
  let eventHandlers: Map<string, (event: { payload: unknown }) => void>;

  beforeEach(() => {
    vi.clearAllMocks();
    eventHandlers = new Map();

    // Mock listen to capture event handlers
    mockedListen.mockImplementation((eventName, handler) => {
      eventHandlers.set(eventName as string, handler as (event: { payload: unknown }) => void);
      return Promise.resolve(() => {});
    });
  });

  function triggerEvent(eventName: string, payload?: unknown) {
    const handler = eventHandlers.get(eventName);
    if (handler) {
      act(() => {
        handler({ payload });
      });
    }
  }

  describe('Initial State', () => {
    it('renders with listening state by default', () => {
      render(<StatusIndicator />);

      expect(screen.getByText('Listening')).toBeInTheDocument();
    });

    it('is not visible initially', () => {
      const { container } = render(<StatusIndicator />);

      const indicatorContainer = container.querySelector('.indicator-container');
      expect(indicatorContainer).not.toHaveClass('visible');
    });

    it('registers event listeners on mount', () => {
      render(<StatusIndicator />);

      expect(mockedListen).toHaveBeenCalledWith('indicator-state', expect.any(Function));
      expect(mockedListen).toHaveBeenCalledWith('indicator-hide', expect.any(Function));
      expect(mockedListen).toHaveBeenCalledWith('indicator-show', expect.any(Function));
    });
  });

  describe('Listening State', () => {
    it('shows listening state with default message', () => {
      render(<StatusIndicator />);

      triggerEvent('indicator-state', { state: 'listening' });

      expect(screen.getByText('Listening')).toBeInTheDocument();
    });

    it('shows listening state with custom message', () => {
      render(<StatusIndicator />);

      triggerEvent('indicator-state', { state: 'listening', message: 'Recording...' });

      expect(screen.getByText('Recording...')).toBeInTheDocument();
    });

    it('shows pulsing dot for listening state', () => {
      const { container } = render(<StatusIndicator />);

      triggerEvent('indicator-state', { state: 'listening' });

      expect(container.querySelector('.pulsing-dot')).toBeInTheDocument();
    });
  });

  describe('Thinking State', () => {
    it('shows thinking state with default message', () => {
      render(<StatusIndicator />);

      triggerEvent('indicator-state', { state: 'thinking' });

      expect(screen.getByText('Thinking')).toBeInTheDocument();
    });

    it('shows thinking state with custom message', () => {
      render(<StatusIndicator />);

      triggerEvent('indicator-state', { state: 'thinking', message: 'Transcribing...' });

      expect(screen.getByText('Transcribing...')).toBeInTheDocument();
    });

    it('shows spinner for thinking state', () => {
      const { container } = render(<StatusIndicator />);

      triggerEvent('indicator-state', { state: 'thinking' });

      expect(container.querySelector('.spinner')).toBeInTheDocument();
    });
  });

  describe('Done State', () => {
    it('shows done state with default message', () => {
      render(<StatusIndicator />);

      triggerEvent('indicator-state', { state: 'done' });

      expect(screen.getByText('Done')).toBeInTheDocument();
    });

    it('shows done state with custom message', () => {
      render(<StatusIndicator />);

      triggerEvent('indicator-state', { state: 'done', message: 'Copied to clipboard' });

      expect(screen.getByText('Copied to clipboard')).toBeInTheDocument();
    });

    it('shows done icon', () => {
      const { container } = render(<StatusIndicator />);

      triggerEvent('indicator-state', { state: 'done' });

      const icon = container.querySelector('.icon.done');
      expect(icon).toBeInTheDocument();
    });

    it('done icon has correct styles', () => {
      const { container } = render(<StatusIndicator />);

      triggerEvent('indicator-state', { state: 'done' });

      const svg = container.querySelector('.icon.done');
      expect(svg).toBeInTheDocument();
    });
  });

  describe('Error State', () => {
    it('shows error state with default message', () => {
      render(<StatusIndicator />);

      triggerEvent('indicator-state', { state: 'error' });

      expect(screen.getByText('Error')).toBeInTheDocument();
    });

    it('shows error state with custom message', () => {
      render(<StatusIndicator />);

      triggerEvent('indicator-state', { state: 'error', message: 'Microphone not available' });

      expect(screen.getByText('Microphone not available')).toBeInTheDocument();
    });

    it('shows error icon', () => {
      const { container } = render(<StatusIndicator />);

      triggerEvent('indicator-state', { state: 'error' });

      const icon = container.querySelector('.icon.error');
      expect(icon).toBeInTheDocument();
    });

    it('applies error class to pill', () => {
      const { container } = render(<StatusIndicator />);

      triggerEvent('indicator-state', { state: 'error' });

      const pill = container.querySelector('.indicator-pill');
      expect(pill).toHaveClass('error');
    });
  });

  describe('Visibility', () => {
    it('becomes visible when indicator-state event is triggered', () => {
      const { container } = render(<StatusIndicator />);

      triggerEvent('indicator-state', { state: 'listening' });

      const indicatorContainer = container.querySelector('.indicator-container');
      expect(indicatorContainer).toHaveClass('visible');
    });

    it('becomes visible when indicator-show event is triggered', () => {
      const { container } = render(<StatusIndicator />);

      triggerEvent('indicator-show');

      const indicatorContainer = container.querySelector('.indicator-container');
      expect(indicatorContainer).toHaveClass('visible');
    });

    it('hides when indicator-hide event is triggered', () => {
      const { container } = render(<StatusIndicator />);

      // First show it
      triggerEvent('indicator-state', { state: 'listening' });
      expect(container.querySelector('.indicator-container')).toHaveClass('visible');

      // Then hide it
      triggerEvent('indicator-hide');
      expect(container.querySelector('.indicator-container')).not.toHaveClass('visible');
    });
  });

  describe('State Transitions', () => {
    it('can transition between all states', () => {
      const { container } = render(<StatusIndicator />);

      // Start listening
      triggerEvent('indicator-state', { state: 'listening' });
      expect(screen.getByText('Listening')).toBeInTheDocument();
      expect(container.querySelector('.pulsing-dot')).toBeInTheDocument();

      // Switch to thinking
      triggerEvent('indicator-state', { state: 'thinking', message: 'Processing...' });
      expect(screen.getByText('Processing...')).toBeInTheDocument();
      expect(container.querySelector('.spinner')).toBeInTheDocument();

      // Switch to done
      triggerEvent('indicator-state', { state: 'done', message: 'Copied!' });
      expect(screen.getByText('Copied!')).toBeInTheDocument();
      expect(container.querySelector('.icon.done')).toBeInTheDocument();

      // Switch to error
      triggerEvent('indicator-state', { state: 'error', message: 'Failed' });
      expect(screen.getByText('Failed')).toBeInTheDocument();
      expect(container.querySelector('.icon.error')).toBeInTheDocument();
    });
  });

  describe('CSS Styles', () => {
    it('includes required CSS styles', () => {
      const { container } = render(<StatusIndicator />);

      const styleTag = container.querySelector('style');
      expect(styleTag).toBeInTheDocument();
      expect(styleTag?.textContent).toContain('.indicator-container');
      expect(styleTag?.textContent).toContain('.indicator-pill');
      expect(styleTag?.textContent).toContain('.pulsing-dot');
      expect(styleTag?.textContent).toContain('.spinner');
    });
  });
});
