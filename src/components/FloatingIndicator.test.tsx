import { describe, it, expect } from 'vitest';
import { render, screen } from '@testing-library/react';
import FloatingIndicator from './FloatingIndicator';

describe('FloatingIndicator Component', () => {
  it('renders recording state in transcribe mode', () => {
    render(<FloatingIndicator isRecording={true} text="" mode="transcribe" />);

    expect(screen.getByText('Recording...')).toBeInTheDocument();
  });

  it('renders recording state in prompt mode', () => {
    render(<FloatingIndicator isRecording={true} text="" mode="prompt" />);

    expect(screen.getByText('Listening for instruction...')).toBeInTheDocument();
  });

  it('renders completed state with text', () => {
    render(<FloatingIndicator isRecording={false} text="Hello world" mode="transcribe" />);

    expect(screen.getByText('Hello world')).toBeInTheDocument();
  });

  it('renders default message when no text', () => {
    render(<FloatingIndicator isRecording={false} text="" mode="transcribe" />);

    expect(screen.getByText('Copied to clipboard')).toBeInTheDocument();
  });

  it('applies pulse animation when recording', () => {
    const { container } = render(<FloatingIndicator isRecording={true} text="" mode="transcribe" />);

    const indicator = container.querySelector('.animate-pulse');
    expect(indicator).toBeInTheDocument();
  });

  it('applies red background when recording in transcribe mode', () => {
    const { container } = render(<FloatingIndicator isRecording={true} text="" mode="transcribe" />);

    const indicator = container.querySelector('.bg-red-500\\/90');
    expect(indicator).toBeInTheDocument();
  });

  it('applies purple background when recording in prompt mode', () => {
    const { container } = render(<FloatingIndicator isRecording={true} text="" mode="prompt" />);

    const indicator = container.querySelector('.bg-purple-500\\/90');
    expect(indicator).toBeInTheDocument();
  });

  it('applies white background when not recording', () => {
    const { container } = render(<FloatingIndicator isRecording={false} text="Test" mode="transcribe" />);

    const indicator = container.querySelector('.bg-white\\/90');
    expect(indicator).toBeInTheDocument();
  });

  it('shows checkmark icon when not recording', () => {
    const { container } = render(<FloatingIndicator isRecording={false} text="Test" mode="transcribe" />);

    const svg = container.querySelector('svg');
    expect(svg).toBeInTheDocument();
    expect(svg).toHaveClass('text-green-500');
  });

  it('shows purple checkmark in prompt mode when not recording', () => {
    const { container } = render(<FloatingIndicator isRecording={false} text="Test" mode="prompt" />);

    const svg = container.querySelector('svg');
    expect(svg).toBeInTheDocument();
    expect(svg).toHaveClass('text-purple-500');
  });

  it('truncates long text', () => {
    const longText = 'This is a very long text that should be truncated to fit within the indicator';
    const { container } = render(<FloatingIndicator isRecording={false} text={longText} mode="transcribe" />);

    const textSpan = container.querySelector('.truncate');
    expect(textSpan).toBeInTheDocument();
  });

  it('defaults to transcribe mode', () => {
    render(<FloatingIndicator isRecording={true} text="" />);

    expect(screen.getByText('Recording...')).toBeInTheDocument();
  });
});
