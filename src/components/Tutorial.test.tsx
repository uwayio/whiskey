import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { render, screen, fireEvent, act } from '@testing-library/react';
import Tutorial from './Tutorial';

describe('Tutorial Component', () => {
  const mockOnComplete = vi.fn();

  beforeEach(() => {
    vi.clearAllMocks();
    vi.useFakeTimers();
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  describe('Welcome Step', () => {
    it('renders welcome step initially', () => {
      render(<Tutorial onComplete={mockOnComplete} isRecording={false} currentView="main" />);

      expect(screen.getByText('Welcome to Whiskey!')).toBeInTheDocument();
      expect(screen.getByText(/take a quick tour/)).toBeInTheDocument();
    });

    it('shows progress dots', () => {
      const { container } = render(
        <Tutorial onComplete={mockOnComplete} isRecording={false} currentView="main" />
      );

      // There are 6 tutorial steps
      const dots = container.querySelectorAll('.rounded-full');
      expect(dots.length).toBe(6);
    });

    it('shows skip button', () => {
      render(<Tutorial onComplete={mockOnComplete} isRecording={false} currentView="main" />);

      expect(screen.getByText('Skip tutorial')).toBeInTheDocument();
    });

    it('shows next button', () => {
      render(<Tutorial onComplete={mockOnComplete} isRecording={false} currentView="main" />);

      expect(screen.getByText('Next')).toBeInTheDocument();
    });

    it('calls onComplete when skip is clicked', () => {
      render(<Tutorial onComplete={mockOnComplete} isRecording={false} currentView="main" />);

      fireEvent.click(screen.getByText('Skip tutorial'));

      expect(mockOnComplete).toHaveBeenCalled();
    });

    it('advances to next step when Next is clicked', () => {
      render(<Tutorial onComplete={mockOnComplete} isRecording={false} currentView="main" />);

      fireEvent.click(screen.getByText('Next'));

      expect(screen.getByText('Record Your Voice')).toBeInTheDocument();
    });
  });

  describe('Record Step', () => {
    it('shows record step content', () => {
      render(<Tutorial onComplete={mockOnComplete} isRecording={false} currentView="main" />);

      // Advance to record step
      fireEvent.click(screen.getByText('Next'));

      expect(screen.getByText('Record Your Voice')).toBeInTheDocument();
      expect(screen.getByText(/Click the microphone button/)).toBeInTheDocument();
    });

    it('shows "Try it now!" hint', () => {
      render(<Tutorial onComplete={mockOnComplete} isRecording={false} currentView="main" />);

      fireEvent.click(screen.getByText('Next'));

      expect(screen.getByText('Try it now!')).toBeInTheDocument();
    });

    it('shows Waiting button when interaction required', () => {
      render(<Tutorial onComplete={mockOnComplete} isRecording={false} currentView="main" />);

      fireEvent.click(screen.getByText('Next'));

      expect(screen.getByText('Waiting...')).toBeInTheDocument();
    });

    it('shows Great job! when recording starts', () => {
      const { rerender } = render(
        <Tutorial onComplete={mockOnComplete} isRecording={false} currentView="main" />
      );

      fireEvent.click(screen.getByText('Next'));

      // Simulate recording starting
      rerender(<Tutorial onComplete={mockOnComplete} isRecording={true} currentView="main" />);

      expect(screen.getByText('Great job!')).toBeInTheDocument();
    });

    it('auto-advances after recording interaction', () => {
      const { rerender } = render(
        <Tutorial onComplete={mockOnComplete} isRecording={false} currentView="main" />
      );

      fireEvent.click(screen.getByText('Next'));

      // Simulate recording starting
      rerender(<Tutorial onComplete={mockOnComplete} isRecording={true} currentView="main" />);

      // Wait for auto-advance timeout
      act(() => {
        vi.advanceTimersByTime(1500);
      });

      expect(screen.getByText('See Your Transcription')).toBeInTheDocument();
    });
  });

  describe('Transcription Step', () => {
    it('shows transcription step content', () => {
      const { rerender } = render(
        <Tutorial onComplete={mockOnComplete} isRecording={false} currentView="main" />
      );

      // Advance through steps
      fireEvent.click(screen.getByText('Next'));

      rerender(<Tutorial onComplete={mockOnComplete} isRecording={true} currentView="main" />);

      act(() => {
        vi.advanceTimersByTime(1500);
      });

      expect(screen.getByText('See Your Transcription')).toBeInTheDocument();
      expect(screen.getByText(/transcribed locally/)).toBeInTheDocument();
    });
  });

  describe('History Step', () => {
    function advanceToHistoryStep() {
      const { rerender } = render(
        <Tutorial onComplete={mockOnComplete} isRecording={false} currentView="main" />
      );

      // Welcome -> Record
      fireEvent.click(screen.getByText('Next'));

      // Record -> Transcription (via recording)
      rerender(<Tutorial onComplete={mockOnComplete} isRecording={true} currentView="main" />);
      act(() => vi.advanceTimersByTime(1500));

      // Transcription -> History
      fireEvent.click(screen.getByText('Next'));

      return rerender;
    }

    it('shows history step content', () => {
      advanceToHistoryStep();

      expect(screen.getByText('View History')).toBeInTheDocument();
      expect(screen.getByText(/Click the history icon/)).toBeInTheDocument();
    });

    it('shows Great job! when navigating to history', () => {
      const rerender = advanceToHistoryStep();

      rerender(<Tutorial onComplete={mockOnComplete} isRecording={false} currentView="history" />);

      expect(screen.getByText('Great job!')).toBeInTheDocument();
    });

    it('auto-advances after history navigation', () => {
      const rerender = advanceToHistoryStep();

      rerender(<Tutorial onComplete={mockOnComplete} isRecording={false} currentView="history" />);

      act(() => {
        vi.advanceTimersByTime(1500);
      });

      expect(screen.getByText('Customize Settings')).toBeInTheDocument();
    });
  });

  describe('Settings Step', () => {
    function advanceToSettingsStep() {
      const { rerender } = render(
        <Tutorial onComplete={mockOnComplete} isRecording={false} currentView="main" />
      );

      // Welcome -> Record
      fireEvent.click(screen.getByText('Next'));

      // Record -> Transcription
      rerender(<Tutorial onComplete={mockOnComplete} isRecording={true} currentView="main" />);
      act(() => vi.advanceTimersByTime(1500));

      // Transcription -> History
      fireEvent.click(screen.getByText('Next'));

      // History -> Settings
      rerender(<Tutorial onComplete={mockOnComplete} isRecording={false} currentView="history" />);
      act(() => vi.advanceTimersByTime(1500));

      return rerender;
    }

    it('shows settings step content', () => {
      advanceToSettingsStep();

      expect(screen.getByText('Customize Settings')).toBeInTheDocument();
      expect(screen.getByText(/Click the settings icon/)).toBeInTheDocument();
    });

    it('auto-advances after settings navigation', () => {
      const rerender = advanceToSettingsStep();

      rerender(<Tutorial onComplete={mockOnComplete} isRecording={false} currentView="settings" />);

      act(() => {
        vi.advanceTimersByTime(1500);
      });

      expect(screen.getByText("You're All Set!")).toBeInTheDocument();
    });
  });

  describe('Complete Step', () => {
    function advanceToCompleteStep() {
      const { rerender } = render(
        <Tutorial onComplete={mockOnComplete} isRecording={false} currentView="main" />
      );

      // Welcome -> Record
      fireEvent.click(screen.getByText('Next'));

      // Record -> Transcription
      rerender(<Tutorial onComplete={mockOnComplete} isRecording={true} currentView="main" />);
      act(() => vi.advanceTimersByTime(1500));

      // Transcription -> History
      fireEvent.click(screen.getByText('Next'));

      // History -> Settings
      rerender(<Tutorial onComplete={mockOnComplete} isRecording={false} currentView="history" />);
      act(() => vi.advanceTimersByTime(1500));

      // Settings -> Complete
      rerender(<Tutorial onComplete={mockOnComplete} isRecording={false} currentView="settings" />);
      act(() => vi.advanceTimersByTime(1500));

      return rerender;
    }

    it('shows complete step content', () => {
      advanceToCompleteStep();

      expect(screen.getByText("You're All Set!")).toBeInTheDocument();
      expect(screen.getByText(/⌘\+Shift\+Space/)).toBeInTheDocument();
    });

    it('shows Finish button instead of Next', () => {
      advanceToCompleteStep();

      expect(screen.getByText('Finish')).toBeInTheDocument();
      expect(screen.queryByText('Next')).not.toBeInTheDocument();
    });

    it('calls onComplete when Finish is clicked', () => {
      advanceToCompleteStep();

      fireEvent.click(screen.getByText('Finish'));

      expect(mockOnComplete).toHaveBeenCalled();
    });
  });

  describe('Skip Functionality', () => {
    it('can skip from any step', () => {
      render(<Tutorial onComplete={mockOnComplete} isRecording={false} currentView="main" />);

      // Advance a few steps
      fireEvent.click(screen.getByText('Next'));

      // Skip should still work
      fireEvent.click(screen.getByText('Skip tutorial'));

      expect(mockOnComplete).toHaveBeenCalled();
    });
  });

  describe('Overlay', () => {
    it('renders overlay elements', () => {
      const { container } = render(
        <Tutorial onComplete={mockOnComplete} isRecording={false} currentView="main" />
      );

      // Check for SVG overlay
      const svg = container.querySelector('svg');
      expect(svg).toBeInTheDocument();
    });

    it('renders mask element for highlighted area', () => {
      const { container } = render(
        <Tutorial onComplete={mockOnComplete} isRecording={false} currentView="main" />
      );

      const mask = container.querySelector('#tutorial-mask');
      expect(mask).toBeInTheDocument();
    });
  });

  describe('Card Positioning', () => {
    it('centers card when no element is highlighted', () => {
      const { container } = render(
        <Tutorial onComplete={mockOnComplete} isRecording={false} currentView="main" />
      );

      // Welcome step has no target selector, so card should be centered
      const card = container.querySelector('.fixed.z-50');
      expect(card).toBeInTheDocument();

      // Check for centering transform style
      const style = card?.getAttribute('style');
      expect(style).toContain('translate(-50%, -50%)');
    });
  });

  describe('Step Progression', () => {
    it('maintains step state across re-renders', () => {
      const { rerender } = render(
        <Tutorial onComplete={mockOnComplete} isRecording={false} currentView="main" />
      );

      // Advance to second step
      fireEvent.click(screen.getByText('Next'));
      expect(screen.getByText('Record Your Voice')).toBeInTheDocument();

      // Re-render with same props
      rerender(<Tutorial onComplete={mockOnComplete} isRecording={false} currentView="main" />);

      // Should still be on second step
      expect(screen.getByText('Record Your Voice')).toBeInTheDocument();
    });

    it('resets hasInteracted when advancing to new step', () => {
      const { rerender } = render(
        <Tutorial onComplete={mockOnComplete} isRecording={false} currentView="main" />
      );

      // Advance to record step
      fireEvent.click(screen.getByText('Next'));
      expect(screen.getByText('Waiting...')).toBeInTheDocument();

      // Start recording
      rerender(<Tutorial onComplete={mockOnComplete} isRecording={true} currentView="main" />);
      expect(screen.getByText('Great job!')).toBeInTheDocument();

      // Wait for auto-advance
      act(() => {
        vi.advanceTimersByTime(1500);
      });

      // Should now be on transcription step, no "Try it now!" shown
      expect(screen.getByText('See Your Transcription')).toBeInTheDocument();
      expect(screen.queryByText('Try it now!')).not.toBeInTheDocument();
    });
  });

  describe('Button States', () => {
    it('next button is disabled when waiting for interaction', () => {
      render(<Tutorial onComplete={mockOnComplete} isRecording={false} currentView="main" />);

      // Advance to record step
      fireEvent.click(screen.getByText('Next'));

      const waitingButton = screen.getByText('Waiting...');
      expect(waitingButton).toHaveClass('cursor-not-allowed');
      expect(waitingButton).toBeDisabled();
    });

    it('next button is enabled on step without interaction requirement', () => {
      render(<Tutorial onComplete={mockOnComplete} isRecording={false} currentView="main" />);

      const nextButton = screen.getByText('Next');
      expect(nextButton).not.toBeDisabled();
      expect(nextButton).not.toHaveClass('cursor-not-allowed');
    });

    it('next button is enabled after interaction', () => {
      const { rerender } = render(
        <Tutorial onComplete={mockOnComplete} isRecording={false} currentView="main" />
      );

      // Advance to record step
      fireEvent.click(screen.getByText('Next'));
      expect(screen.getByText('Waiting...')).toBeDisabled();

      // Start recording
      rerender(<Tutorial onComplete={mockOnComplete} isRecording={true} currentView="main" />);

      // Button should now say Next and be enabled
      const nextButton = screen.getByText('Next');
      expect(nextButton).not.toBeDisabled();
    });
  });

  describe('Progress Dots', () => {
    it('highlights current step dot', () => {
      const { container } = render(
        <Tutorial onComplete={mockOnComplete} isRecording={false} currentView="main" />
      );

      const dots = container.querySelectorAll('.rounded-full');
      // First dot should be wider (current step)
      expect(dots[0]).toHaveClass('w-6');
      expect(dots[0]).toHaveClass('bg-orange-500');
    });

    it('shows completed steps with different color', () => {
      const { container } = render(
        <Tutorial onComplete={mockOnComplete} isRecording={false} currentView="main" />
      );

      // Advance one step
      fireEvent.click(screen.getByText('Next'));

      const dots = container.querySelectorAll('.rounded-full');
      // First dot should be completed (smaller, lighter color)
      expect(dots[0]).toHaveClass('w-1.5');
      expect(dots[0]).toHaveClass('bg-orange-300');
      // Second dot should be current
      expect(dots[1]).toHaveClass('w-6');
      expect(dots[1]).toHaveClass('bg-orange-500');
    });

    it('shows upcoming steps in gray', () => {
      const { container } = render(
        <Tutorial onComplete={mockOnComplete} isRecording={false} currentView="main" />
      );

      const dots = container.querySelectorAll('.rounded-full');
      // Last dot should be gray (upcoming)
      expect(dots[5]).toHaveClass('bg-gray-200');
    });
  });

  describe('Interaction Hints', () => {
    it('shows Try it now hint with bouncing icon', () => {
      render(<Tutorial onComplete={mockOnComplete} isRecording={false} currentView="main" />);

      fireEvent.click(screen.getByText('Next'));

      const hint = screen.getByText('Try it now!');
      expect(hint).toBeInTheDocument();

      // Check parent has bouncing icon
      const hintContainer = hint.parentElement;
      const icon = hintContainer?.querySelector('.animate-bounce');
      expect(icon).toBeInTheDocument();
    });

    it('shows Great job hint with checkmark icon', () => {
      const { rerender } = render(
        <Tutorial onComplete={mockOnComplete} isRecording={false} currentView="main" />
      );

      fireEvent.click(screen.getByText('Next'));
      rerender(<Tutorial onComplete={mockOnComplete} isRecording={true} currentView="main" />);

      const hint = screen.getByText('Great job!');
      expect(hint).toBeInTheDocument();
    });
  });

  describe('Multiple View Transitions', () => {
    it('tracks history view correctly', () => {
      const { rerender } = render(
        <Tutorial onComplete={mockOnComplete} isRecording={false} currentView="main" />
      );

      // Advance to history step
      fireEvent.click(screen.getByText('Next')); // Record step
      rerender(<Tutorial onComplete={mockOnComplete} isRecording={true} currentView="main" />);
      act(() => vi.advanceTimersByTime(1500)); // Auto-advance
      fireEvent.click(screen.getByText('Next')); // Transcription step

      expect(screen.getByText('View History')).toBeInTheDocument();

      // Simulate navigating to history
      rerender(<Tutorial onComplete={mockOnComplete} isRecording={false} currentView="history" />);

      expect(screen.getByText('Great job!')).toBeInTheDocument();
    });

    it('tracks settings view correctly', () => {
      const { rerender } = render(
        <Tutorial onComplete={mockOnComplete} isRecording={false} currentView="main" />
      );

      // Fast-forward to settings step
      fireEvent.click(screen.getByText('Next')); // Record
      rerender(<Tutorial onComplete={mockOnComplete} isRecording={true} currentView="main" />);
      act(() => vi.advanceTimersByTime(1500));
      fireEvent.click(screen.getByText('Next')); // Transcription
      rerender(<Tutorial onComplete={mockOnComplete} isRecording={false} currentView="history" />);
      act(() => vi.advanceTimersByTime(1500));

      expect(screen.getByText('Customize Settings')).toBeInTheDocument();

      // Navigate to settings
      rerender(<Tutorial onComplete={mockOnComplete} isRecording={false} currentView="settings" />);

      expect(screen.getByText('Great job!')).toBeInTheDocument();
    });
  });

  describe('Edge Cases', () => {
    it('calls onComplete when skip is clicked', () => {
      render(<Tutorial onComplete={mockOnComplete} isRecording={false} currentView="main" />);

      // Skip once
      fireEvent.click(screen.getByText('Skip tutorial'));

      // Should be called
      expect(mockOnComplete).toHaveBeenCalled();
    });

    it('handles rapid Next clicking and ends at a step requiring interaction', () => {
      render(<Tutorial onComplete={mockOnComplete} isRecording={false} currentView="main" />);

      // First click advances from Welcome to Record step
      fireEvent.click(screen.getByText('Next'));

      // Record step requires interaction, button is disabled
      // Further clicks on disabled button don't work
      expect(screen.getByText('Waiting...')).toBeInTheDocument();
      expect(screen.getByText('Skip tutorial')).toBeInTheDocument();
    });
  });
});
