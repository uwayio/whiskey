import { describe, it, expect, vi, beforeEach } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/react';
import { invoke } from '@tauri-apps/api/core';
import Vocabulary from './Vocabulary';

// Mock Tauri APIs
vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn(),
}));

const mockedInvoke = vi.mocked(invoke);

const mockVocabularySettings = {
  entries: [
    { term: 'API', replacement: null, category: 'technical', is_user_modified: false },
    { term: 'mike', replacement: 'Mike', category: 'people', is_user_modified: true },
  ],
  enabled_categories: ['technical', 'custom'],
};

const mockCategories = ['people', 'technical', 'medical', 'legal', 'business', 'custom'];

function setupMocks() {
  mockedInvoke.mockImplementation(async (cmd: string) => {
    switch (cmd) {
      case 'get_vocabulary_settings':
        return mockVocabularySettings;
      case 'get_vocabulary_categories':
        return mockCategories;
      case 'get_preset_vocabulary':
        return [];
      case 'save_vocabulary_settings':
        return undefined;
      case 'add_vocabulary_entry':
        return undefined;
      case 'remove_vocabulary_entry':
        return undefined;
      case 'toggle_vocabulary_category':
        return undefined;
      default:
        return undefined;
    }
  });
}

describe('Vocabulary Component', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    setupMocks();
  });

  it('renders vocabulary page with header', async () => {
    render(<Vocabulary onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('Vocabulary')).toBeInTheDocument();
      expect(screen.getByText('Add custom terms to improve transcription accuracy')).toBeInTheDocument();
    });
  });

  it('renders all category cards', async () => {
    render(<Vocabulary onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('People')).toBeInTheDocument();
      expect(screen.getByText('Technical')).toBeInTheDocument();
      expect(screen.getByText('Medical')).toBeInTheDocument();
      expect(screen.getByText('Legal')).toBeInTheDocument();
      expect(screen.getByText('Business')).toBeInTheDocument();
      // Custom appears twice (card + header), so use getAllByText
      expect(screen.getAllByText('Custom').length).toBeGreaterThanOrEqual(1);
    });
  });

  it('shows category descriptions', async () => {
    render(<Vocabulary onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('Names of friends, family, colleagues')).toBeInTheDocument();
      expect(screen.getByText('Programming terms, APIs, tools')).toBeInTheDocument();
      expect(screen.getByText('Your own terms and replacements')).toBeInTheDocument();
    });
  });

  it('loads vocabulary settings on mount', async () => {
    render(<Vocabulary onBack={() => {}} />);

    await waitFor(() => {
      expect(mockedInvoke).toHaveBeenCalledWith('get_vocabulary_settings');
      expect(mockedInvoke).toHaveBeenCalledWith('get_vocabulary_categories');
    });
  });

  it('shows term count for categories', async () => {
    render(<Vocabulary onBack={() => {}} />);

    await waitFor(() => {
      // Technical has 1 entry, People has 1 entry - multiple categories show "1 terms"
      const termCounts = screen.getAllByText('1 terms');
      expect(termCounts.length).toBeGreaterThanOrEqual(1);
    });
  });

  it('renders add entry form', async () => {
    render(<Vocabulary onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByPlaceholderText('Term (e.g., API)')).toBeInTheDocument();
      expect(screen.getByPlaceholderText('Replacement (optional)')).toBeInTheDocument();
      expect(screen.getByRole('button', { name: 'Add' })).toBeInTheDocument();
    });
  });

  it('disables Add button when term is empty', async () => {
    render(<Vocabulary onBack={() => {}} />);

    await waitFor(() => {
      const addButton = screen.getByRole('button', { name: 'Add' });
      expect(addButton).toBeDisabled();
    });
  });

  it('enables Add button when term is entered', async () => {
    render(<Vocabulary onBack={() => {}} />);

    await waitFor(() => {
      const termInput = screen.getByPlaceholderText('Term (e.g., API)');
      fireEvent.change(termInput, { target: { value: 'kubernetes' } });
    });

    const addButton = screen.getByRole('button', { name: 'Add' });
    expect(addButton).not.toBeDisabled();
  });

  it('calls add_vocabulary_entry when adding a term', async () => {
    render(<Vocabulary onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByPlaceholderText('Term (e.g., API)')).toBeInTheDocument();
    });

    const termInput = screen.getByPlaceholderText('Term (e.g., API)');
    const replacementInput = screen.getByPlaceholderText('Replacement (optional)');
    const addButton = screen.getByRole('button', { name: 'Add' });

    fireEvent.change(termInput, { target: { value: 'k8s' } });
    fireEvent.change(replacementInput, { target: { value: 'Kubernetes' } });
    fireEvent.click(addButton);

    await waitFor(() => {
      expect(mockedInvoke).toHaveBeenCalledWith('add_vocabulary_entry', {
        entry: {
          term: 'k8s',
          replacement: 'Kubernetes',
          category: 'custom',
          is_user_modified: true,
        },
      });
    });
  });

  it('clears inputs after adding entry', async () => {
    render(<Vocabulary onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByPlaceholderText('Term (e.g., API)')).toBeInTheDocument();
    });

    const termInput = screen.getByPlaceholderText('Term (e.g., API)') as HTMLInputElement;
    const replacementInput = screen.getByPlaceholderText('Replacement (optional)') as HTMLInputElement;
    const addButton = screen.getByRole('button', { name: 'Add' });

    fireEvent.change(termInput, { target: { value: 'test' } });
    fireEvent.change(replacementInput, { target: { value: 'TEST' } });
    fireEvent.click(addButton);

    await waitFor(() => {
      expect(termInput.value).toBe('');
      expect(replacementInput.value).toBe('');
    });
  });

  it('shows info card about how vocabulary works', async () => {
    render(<Vocabulary onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('How it works')).toBeInTheDocument();
      expect(screen.getByText(/Terms help Whisper recognize specific words better/)).toBeInTheDocument();
    });
  });

  it('shows loading spinner initially', () => {
    // Make invoke hang to show loading state
    mockedInvoke.mockImplementation(() => new Promise(() => {}));

    render(<Vocabulary onBack={() => {}} />);

    // Loading spinner should be present
    expect(document.querySelector('.animate-spin')).toBeInTheDocument();
  });

  it('switches categories when clicking category cards', async () => {
    render(<Vocabulary onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('Technical')).toBeInTheDocument();
    });

    // Click on Technical category (now a div with role="button")
    const technicalCard = screen.getByText('Technical').closest('[role="button"]');
    fireEvent.click(technicalCard!);

    // The selected category content should change
    await waitFor(() => {
      // Technical category should now be selected (has border)
      expect(technicalCard).toHaveClass('border-orange-500');
    });
  });

  it('shows Load Presets button for preset categories', async () => {
    render(<Vocabulary onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('Technical')).toBeInTheDocument();
    });

    // Click on Technical category (now a div with role="button")
    const technicalCard = screen.getByText('Technical').closest('[role="button"]');
    fireEvent.click(technicalCard!);

    await waitFor(() => {
      expect(screen.getByText('Load Presets')).toBeInTheDocument();
    });
  });

  it('does not show Load Presets for custom category', async () => {
    render(<Vocabulary onBack={() => {}} />);

    await waitFor(() => {
      // Custom appears twice (card + header)
      expect(screen.getAllByText('Custom').length).toBeGreaterThanOrEqual(1);
    });

    // Custom is selected by default, should not have Load Presets
    expect(screen.queryByText('Load Presets')).not.toBeInTheDocument();
  });

  it('does not show Load Presets for people category', async () => {
    render(<Vocabulary onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('People')).toBeInTheDocument();
    });

    // Click on People category (now a div with role="button")
    const peopleCard = screen.getByText('People').closest('[role="button"]');
    fireEvent.click(peopleCard!);

    await waitFor(() => {
      // People category should not have Load Presets
      expect(screen.queryByText('Load Presets')).not.toBeInTheDocument();
    });
  });

  it('shows empty state message when no terms in category', async () => {
    // Override mock to return empty entries
    mockedInvoke.mockImplementation(async (cmd: string) => {
      switch (cmd) {
        case 'get_vocabulary_settings':
          return { entries: [], enabled_categories: [] };
        case 'get_vocabulary_categories':
          return mockCategories;
        default:
          return undefined;
      }
    });

    render(<Vocabulary onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText(/No terms yet/)).toBeInTheDocument();
    });
  });

  it('calls toggle_vocabulary_category when toggling category', async () => {
    render(<Vocabulary onBack={() => {}} />);

    await waitFor(() => {
      expect(screen.getByText('Technical')).toBeInTheDocument();
    });

    // Find the toggle switch inside Technical card (now a div with role="button")
    const technicalCard = screen.getByText('Technical').closest('[role="button"]');
    const toggleButton = technicalCard?.querySelector('button');

    if (toggleButton) {
      fireEvent.click(toggleButton);

      await waitFor(() => {
        expect(mockedInvoke).toHaveBeenCalledWith('toggle_vocabulary_category', {
          category: 'technical',
          enabled: false, // Was enabled, now toggling off
        });
      });
    }
  });
});
