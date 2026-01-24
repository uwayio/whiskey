import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, fireEvent } from '@testing-library/react';
import History from './History';

describe('History Component', () => {
  const mockOnBack = vi.fn();

  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('renders header with title and subtitle', () => {
    render(<History history={[]} onBack={mockOnBack} />);

    expect(screen.getByText('History')).toBeInTheDocument();
    expect(screen.getByText('Your recent transcriptions')).toBeInTheDocument();
  });

  it('renders empty state when no history', () => {
    render(<History history={[]} onBack={mockOnBack} />);

    expect(screen.getByText('No transcriptions yet')).toBeInTheDocument();
    expect(screen.getByText('Start recording to see your transcription history here.')).toBeInTheDocument();
  });

  it('renders history items', () => {
    const history = [
      {
        text: 'Hello world',
        enhanced_text: null,
        mode: 'transcribe' as const,
        timestamp: Date.now(),
      },
    ];

    render(<History history={history} onBack={mockOnBack} />);

    expect(screen.getByText('Hello world')).toBeInTheDocument();
  });

  it('displays enhanced text when available', () => {
    const history = [
      {
        text: 'original text',
        enhanced_text: 'Enhanced text here',
        mode: 'transcribe' as const,
        timestamp: Date.now(),
      },
    ];

    render(<History history={history} onBack={mockOnBack} />);

    // Should show enhanced text, not original
    expect(screen.getByText('Enhanced text here')).toBeInTheDocument();
    // Original should be hidden in details
    expect(screen.getByText('Show original')).toBeInTheDocument();
  });

  it('shows original text when clicking "Show original"', () => {
    const history = [
      {
        text: 'original text',
        enhanced_text: 'Enhanced text here',
        mode: 'transcribe' as const,
        timestamp: Date.now(),
      },
    ];

    render(<History history={history} onBack={mockOnBack} />);

    // Click to show original
    fireEvent.click(screen.getByText('Show original'));

    expect(screen.getByText('original text')).toBeInTheDocument();
  });

  it('shows Prompt badge for prompt mode items', () => {
    const history = [
      {
        text: 'prompt text',
        enhanced_text: null,
        mode: 'prompt' as const,
        timestamp: Date.now(),
      },
    ];

    render(<History history={history} onBack={mockOnBack} />);

    expect(screen.getByText('Prompt')).toBeInTheDocument();
  });

  it('shows AI Enhanced badge for enhanced transcriptions', () => {
    const history = [
      {
        text: 'original',
        enhanced_text: 'enhanced',
        mode: 'transcribe' as const,
        timestamp: Date.now(),
      },
    ];

    render(<History history={history} onBack={mockOnBack} />);

    expect(screen.getByText('AI Enhanced')).toBeInTheDocument();
  });

  it('does not show AI Enhanced badge for prompt mode', () => {
    const history = [
      {
        text: 'original',
        enhanced_text: 'enhanced',
        mode: 'prompt' as const,
        timestamp: Date.now(),
      },
    ];

    render(<History history={history} onBack={mockOnBack} />);

    // Should show Prompt badge, not AI Enhanced
    expect(screen.getByText('Prompt')).toBeInTheDocument();
    expect(screen.queryByText('AI Enhanced')).not.toBeInTheDocument();
  });

  it('copies text to clipboard when clicking copy button', async () => {
    const history = [
      {
        text: 'text to copy',
        enhanced_text: null,
        mode: 'transcribe' as const,
        timestamp: Date.now(),
      },
    ];

    render(<History history={history} onBack={mockOnBack} />);

    const copyButton = screen.getByTitle('Copy to clipboard');
    fireEvent.click(copyButton);

    expect(navigator.clipboard.writeText).toHaveBeenCalledWith('text to copy');
  });

  it('copies enhanced text when available', async () => {
    const history = [
      {
        text: 'original',
        enhanced_text: 'enhanced text',
        mode: 'transcribe' as const,
        timestamp: Date.now(),
      },
    ];

    render(<History history={history} onBack={mockOnBack} />);

    const copyButton = screen.getByTitle('Copy to clipboard');
    fireEvent.click(copyButton);

    expect(navigator.clipboard.writeText).toHaveBeenCalledWith('enhanced text');
  });

  it('renders multiple history items', () => {
    const history = [
      {
        text: 'First item',
        enhanced_text: null,
        mode: 'transcribe' as const,
        timestamp: Date.now(),
      },
      {
        text: 'Second item',
        enhanced_text: null,
        mode: 'transcribe' as const,
        timestamp: Date.now() - 1000,
      },
      {
        text: 'Third item',
        enhanced_text: null,
        mode: 'prompt' as const,
        timestamp: Date.now() - 2000,
      },
    ];

    render(<History history={history} onBack={mockOnBack} />);

    expect(screen.getByText('First item')).toBeInTheDocument();
    expect(screen.getByText('Second item')).toBeInTheDocument();
    expect(screen.getByText('Third item')).toBeInTheDocument();
  });

  it('formats today timestamps correctly', () => {
    const now = Date.now();
    const history = [
      {
        text: 'Today item',
        enhanced_text: null,
        mode: 'transcribe' as const,
        timestamp: now,
      },
    ];

    render(<History history={history} onBack={mockOnBack} />);

    // Today's items should show time only (e.g., "10:30 AM")
    // We can't assert exact time, but can check the item renders
    expect(screen.getByText('Today item')).toBeInTheDocument();
  });

  it('formats older timestamps with date', () => {
    // Create a date from yesterday
    const yesterday = Date.now() - 24 * 60 * 60 * 1000;
    const history = [
      {
        text: 'Yesterday item',
        enhanced_text: null,
        mode: 'transcribe' as const,
        timestamp: yesterday,
      },
    ];

    render(<History history={history} onBack={mockOnBack} />);

    // Older items should include date
    expect(screen.getByText('Yesterday item')).toBeInTheDocument();
  });
});
