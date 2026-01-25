import { describe, it, expect, vi } from 'vitest';
import { render, screen, fireEvent } from '@testing-library/react';
import Sidebar from './Sidebar';

describe('Sidebar Component', () => {
  it('renders logo and app name', () => {
    render(<Sidebar currentView="main" onViewChange={() => {}} />);

    expect(screen.getByText('Whiskey')).toBeInTheDocument();
    expect(screen.getByText('Beta')).toBeInTheDocument();
  });

  it('renders navigation items', () => {
    render(<Sidebar currentView="main" onViewChange={() => {}} />);

    expect(screen.getByText('Home')).toBeInTheDocument();
    expect(screen.getByText('History')).toBeInTheDocument();
    expect(screen.getByText('Vocabulary')).toBeInTheDocument();
  });

  it('renders settings button', () => {
    render(<Sidebar currentView="main" onViewChange={() => {}} />);

    // Settings button has a title attribute
    const settingsButton = screen.getByTitle('Settings');
    expect(settingsButton).toBeInTheDocument();
  });

  it('renders tutorial button', () => {
    render(<Sidebar currentView="main" onViewChange={() => {}} />);

    const tutorialButton = screen.getByTitle('Show Tutorial');
    expect(tutorialButton).toBeInTheDocument();
  });

  it('shows version info', () => {
    render(<Sidebar currentView="main" onViewChange={() => {}} />);

    expect(screen.getByText('Local Transcription')).toBeInTheDocument();
    expect(screen.getByText('Whisper.cpp')).toBeInTheDocument();
  });

  it('highlights current view in navigation', () => {
    render(<Sidebar currentView="main" onViewChange={() => {}} />);

    const homeButton = screen.getByText('Home').closest('button');
    expect(homeButton).toHaveClass('bg-orange-50');
    expect(homeButton).toHaveClass('text-orange-600');
  });

  it('highlights history when selected', () => {
    render(<Sidebar currentView="history" onViewChange={() => {}} />);

    const historyButton = screen.getByText('History').closest('button');
    expect(historyButton).toHaveClass('bg-orange-50');
    expect(historyButton).toHaveClass('text-orange-600');

    const homeButton = screen.getByText('Home').closest('button');
    expect(homeButton).not.toHaveClass('bg-orange-50');
  });

  it('highlights settings button when settings view is active', () => {
    render(<Sidebar currentView="settings" onViewChange={() => {}} />);

    const settingsButton = screen.getByTitle('Settings');
    expect(settingsButton).toHaveClass('bg-orange-50');
    expect(settingsButton).toHaveClass('text-orange-600');
  });

  it('calls onViewChange when clicking Home', () => {
    const mockOnViewChange = vi.fn();
    render(<Sidebar currentView="settings" onViewChange={mockOnViewChange} />);

    fireEvent.click(screen.getByText('Home'));

    expect(mockOnViewChange).toHaveBeenCalledWith('main');
  });

  it('calls onViewChange when clicking History', () => {
    const mockOnViewChange = vi.fn();
    render(<Sidebar currentView="main" onViewChange={mockOnViewChange} />);

    fireEvent.click(screen.getByText('History'));

    expect(mockOnViewChange).toHaveBeenCalledWith('history');
  });

  it('calls onViewChange when clicking Vocabulary', () => {
    const mockOnViewChange = vi.fn();
    render(<Sidebar currentView="main" onViewChange={mockOnViewChange} />);

    fireEvent.click(screen.getByText('Vocabulary'));

    expect(mockOnViewChange).toHaveBeenCalledWith('vocabulary');
  });

  it('highlights vocabulary when selected', () => {
    render(<Sidebar currentView="vocabulary" onViewChange={() => {}} />);

    const vocabButton = screen.getByText('Vocabulary').closest('button');
    expect(vocabButton).toHaveClass('bg-orange-50');
    expect(vocabButton).toHaveClass('text-orange-600');

    const homeButton = screen.getByText('Home').closest('button');
    expect(homeButton).not.toHaveClass('bg-orange-50');
  });

  it('calls onViewChange when clicking Settings', () => {
    const mockOnViewChange = vi.fn();
    render(<Sidebar currentView="main" onViewChange={mockOnViewChange} />);

    fireEvent.click(screen.getByTitle('Settings'));

    expect(mockOnViewChange).toHaveBeenCalledWith('settings');
  });

  it('calls onStartTutorial when clicking tutorial button', () => {
    const mockOnStartTutorial = vi.fn();
    render(<Sidebar currentView="main" onViewChange={() => {}} onStartTutorial={mockOnStartTutorial} />);

    fireEvent.click(screen.getByTitle('Show Tutorial'));

    expect(mockOnStartTutorial).toHaveBeenCalled();
  });

  it('handles missing onStartTutorial gracefully', () => {
    render(<Sidebar currentView="main" onViewChange={() => {}} />);

    // Should not throw when clicking without handler
    const tutorialButton = screen.getByTitle('Show Tutorial');
    expect(() => fireEvent.click(tutorialButton)).not.toThrow();
  });
});
