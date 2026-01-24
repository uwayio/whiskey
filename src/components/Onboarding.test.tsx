import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/react';
import { invoke } from '@tauri-apps/api/core';
import Onboarding from './Onboarding';

vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn(),
}));

vi.mock('@tauri-apps/api/event', () => ({
  listen: vi.fn(() => Promise.resolve(() => {})),
}));

const mockedInvoke = vi.mocked(invoke);

describe('Onboarding Component', () => {
  const mockOnComplete = vi.fn();

  beforeEach(() => {
    vi.clearAllMocks();
    mockedInvoke.mockResolvedValue(undefined);
  });

  describe('Welcome Step', () => {
    it('renders welcome screen initially', () => {
      render(<Onboarding onComplete={mockOnComplete} />);

      expect(screen.getByText('Welcome to Whiskey')).toBeInTheDocument();
      expect(screen.getByText(/Voice-to-text transcription/)).toBeInTheDocument();
      expect(screen.getByText('Get Started')).toBeInTheDocument();
    });

    it('navigates to model step when clicking Get Started', () => {
      render(<Onboarding onComplete={mockOnComplete} />);

      fireEvent.click(screen.getByText('Get Started'));

      expect(screen.getByText('Choose a Model')).toBeInTheDocument();
      expect(screen.getByText('Step 1 of 2')).toBeInTheDocument();
    });
  });

  describe('Model Step', () => {
    it('shows model selection options', () => {
      render(<Onboarding onComplete={mockOnComplete} />);
      fireEvent.click(screen.getByText('Get Started'));

      expect(screen.getByText('Tiny')).toBeInTheDocument();
      expect(screen.getByText('75MB')).toBeInTheDocument();
      expect(screen.getByText('Base')).toBeInTheDocument();
      expect(screen.getByText('142MB')).toBeInTheDocument();
      expect(screen.getByText('Small')).toBeInTheDocument();
      expect(screen.getByText('466MB')).toBeInTheDocument();
    });

    it('shows model descriptions', () => {
      render(<Onboarding onComplete={mockOnComplete} />);
      fireEvent.click(screen.getByText('Get Started'));

      expect(screen.getByText('Fastest, basic accuracy')).toBeInTheDocument();
      expect(screen.getByText('Balanced speed & accuracy')).toBeInTheDocument();
      expect(screen.getByText('Best accuracy, slower')).toBeInTheDocument();
    });

    it('selects base model by default', () => {
      render(<Onboarding onComplete={mockOnComplete} />);
      fireEvent.click(screen.getByText('Get Started'));

      const baseButton = screen.getByText('Base').closest('button');
      expect(baseButton).toHaveClass('bg-orange-50');
      expect(baseButton).toHaveClass('border-orange-500');
    });

    it('allows selecting different models', () => {
      render(<Onboarding onComplete={mockOnComplete} />);
      fireEvent.click(screen.getByText('Get Started'));

      // Click on Tiny
      fireEvent.click(screen.getByText('Tiny'));

      const tinyButton = screen.getByText('Tiny').closest('button');
      expect(tinyButton).toHaveClass('bg-orange-50');
    });

    it('shows download button', () => {
      render(<Onboarding onComplete={mockOnComplete} />);
      fireEvent.click(screen.getByText('Get Started'));

      expect(screen.getByText('Download & Continue')).toBeInTheDocument();
    });

    it('calls invoke to download model', async () => {
      render(<Onboarding onComplete={mockOnComplete} />);
      fireEvent.click(screen.getByText('Get Started'));

      fireEvent.click(screen.getByText('Download & Continue'));

      await waitFor(() => {
        expect(mockedInvoke).toHaveBeenCalledWith('download_whisper_model', { model: 'base' });
      });
    });

    it('shows downloading state', async () => {
      // Make invoke hang to test loading state
      mockedInvoke.mockImplementation(() => new Promise(() => {}));

      render(<Onboarding onComplete={mockOnComplete} />);
      fireEvent.click(screen.getByText('Get Started'));
      fireEvent.click(screen.getByText('Download & Continue'));

      await waitFor(() => {
        expect(screen.getByText(/Downloading/)).toBeInTheDocument();
      });
    });

    it('shows error on download failure', async () => {
      mockedInvoke.mockRejectedValue(new Error('Network error'));

      render(<Onboarding onComplete={mockOnComplete} />);
      fireEvent.click(screen.getByText('Get Started'));
      fireEvent.click(screen.getByText('Download & Continue'));

      await waitFor(() => {
        expect(screen.getByText(/Download failed/)).toBeInTheDocument();
      });
    });

    it('navigates to API step after successful download', async () => {
      mockedInvoke.mockResolvedValue(undefined);

      render(<Onboarding onComplete={mockOnComplete} />);
      fireEvent.click(screen.getByText('Get Started'));
      fireEvent.click(screen.getByText('Download & Continue'));

      await waitFor(() => {
        expect(screen.getByText('AI Enhancement')).toBeInTheDocument();
        expect(screen.getByText('Step 2 of 2 · Optional')).toBeInTheDocument();
      });
    });
  });

  describe('API Step', () => {
    beforeEach(async () => {
      mockedInvoke.mockResolvedValue(undefined);
    });

    async function navigateToApiStep() {
      render(<Onboarding onComplete={mockOnComplete} />);
      fireEvent.click(screen.getByText('Get Started'));
      fireEvent.click(screen.getByText('Download & Continue'));
      await waitFor(() => {
        expect(screen.getByText('AI Enhancement')).toBeInTheDocument();
      });
    }

    it('shows AI provider options', async () => {
      await navigateToApiStep();

      expect(screen.getByText('None')).toBeInTheDocument();
      expect(screen.getByText('OpenAI')).toBeInTheDocument();
      expect(screen.getByText('Claude')).toBeInTheDocument();
    });

    it('shows provider descriptions', async () => {
      await navigateToApiStep();

      expect(screen.getByText('Use raw transcription only')).toBeInTheDocument();
      expect(screen.getByText('GPT-4 for text enhancement')).toBeInTheDocument();
      expect(screen.getByText('Claude for text enhancement')).toBeInTheDocument();
    });

    it('selects None by default', async () => {
      await navigateToApiStep();

      const noneButton = screen.getByText('None').closest('button');
      expect(noneButton).toHaveClass('bg-orange-50');
    });

    it('does not show API key input when None is selected', async () => {
      await navigateToApiStep();

      expect(screen.queryByPlaceholderText(/sk-/)).not.toBeInTheDocument();
    });

    it('shows API key input when OpenAI is selected', async () => {
      await navigateToApiStep();

      fireEvent.click(screen.getByText('OpenAI'));

      expect(screen.getByPlaceholderText('sk-...')).toBeInTheDocument();
      expect(screen.getByText('Get your key')).toBeInTheDocument();
    });

    it('shows API key input when Claude is selected', async () => {
      await navigateToApiStep();

      fireEvent.click(screen.getByText('Claude'));

      expect(screen.getByPlaceholderText('sk-ant-...')).toBeInTheDocument();
    });

    it('shows security notice for API key', async () => {
      await navigateToApiStep();
      fireEvent.click(screen.getByText('OpenAI'));

      expect(screen.getByText(/stored locally/)).toBeInTheDocument();
    });

    it('shows "Skip for now" when provider selected but no key entered', async () => {
      await navigateToApiStep();
      fireEvent.click(screen.getByText('OpenAI'));

      expect(screen.getByText('Skip for now')).toBeInTheDocument();
    });

    it('shows "Complete Setup" when None selected', async () => {
      await navigateToApiStep();

      expect(screen.getByText('Complete Setup')).toBeInTheDocument();
    });

    it('shows "Complete Setup" when API key is entered', async () => {
      await navigateToApiStep();
      fireEvent.click(screen.getByText('OpenAI'));

      const input = screen.getByPlaceholderText('sk-...');
      fireEvent.change(input, { target: { value: 'sk-test-key' } });

      expect(screen.getByText('Complete Setup')).toBeInTheDocument();
    });

    it('saves settings on complete', async () => {
      await navigateToApiStep();

      fireEvent.click(screen.getByText('Complete Setup'));

      await waitFor(() => {
        expect(mockedInvoke).toHaveBeenCalledWith('save_settings', {
          settings: expect.objectContaining({
            ai_provider: 'none',
            whisper_model: 'base',
            hotkey: 'CommandOrControl+Shift+Space',
            recording_mode: 'hold',
            auto_paste: true,
          }),
        });
      });
    });

    it('saves OpenAI API key when provided', async () => {
      await navigateToApiStep();
      fireEvent.click(screen.getByText('OpenAI'));

      const input = screen.getByPlaceholderText('sk-...');
      fireEvent.change(input, { target: { value: 'sk-test-key' } });
      fireEvent.click(screen.getByText('Complete Setup'));

      await waitFor(() => {
        expect(mockedInvoke).toHaveBeenCalledWith('save_settings', {
          settings: expect.objectContaining({
            ai_provider: 'openai',
            openai_api_key: 'sk-test-key',
            anthropic_api_key: '',
          }),
        });
      });
    });

    it('saves Anthropic API key when provided', async () => {
      await navigateToApiStep();
      fireEvent.click(screen.getByText('Claude'));

      const input = screen.getByPlaceholderText('sk-ant-...');
      fireEvent.change(input, { target: { value: 'sk-ant-test-key' } });
      fireEvent.click(screen.getByText('Complete Setup'));

      await waitFor(() => {
        expect(mockedInvoke).toHaveBeenCalledWith('save_settings', {
          settings: expect.objectContaining({
            ai_provider: 'anthropic',
            anthropic_api_key: 'sk-ant-test-key',
            openai_api_key: '',
          }),
        });
      });
    });
  });

  describe('Complete Step', () => {
    async function navigateToCompleteStep() {
      mockedInvoke.mockResolvedValue(undefined);
      render(<Onboarding onComplete={mockOnComplete} />);
      fireEvent.click(screen.getByText('Get Started'));
      fireEvent.click(screen.getByText('Download & Continue'));
      await waitFor(() => {
        expect(screen.getByText('AI Enhancement')).toBeInTheDocument();
      });
      fireEvent.click(screen.getByText('Complete Setup'));
      await waitFor(() => {
        expect(screen.getByText("You're all set!")).toBeInTheDocument();
      });
    }

    it('shows completion screen', async () => {
      await navigateToCompleteStep();

      expect(screen.getByText("You're all set!")).toBeInTheDocument();
      expect(screen.getByText('Start Using Whiskey')).toBeInTheDocument();
    });

    it('shows keyboard shortcut', async () => {
      await navigateToCompleteStep();

      expect(screen.getByText(/⌘\+Shift\+Space/)).toBeInTheDocument();
    });

    it('calls onComplete when clicking Start Using Whiskey', async () => {
      await navigateToCompleteStep();

      fireEvent.click(screen.getByText('Start Using Whiskey'));

      expect(mockOnComplete).toHaveBeenCalled();
    });
  });
});
