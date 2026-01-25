import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";

interface VocabularyEntry {
  term: string;
  replacement: string | null;
  category: string;
  is_user_modified: boolean;
}

interface VocabularySettings {
  entries: VocabularyEntry[];
  enabled_categories: string[];
}

interface Props {
  onBack: () => void;  // Kept for consistency with other views, may be used later
}

const CATEGORY_LABELS: Record<string, { name: string; description: string; icon: string }> = {
  people: {
    name: "People",
    description: "Names of friends, family, colleagues",
    icon: "M12 4.354a4 4 0 110 5.292M15 21H3v-1a6 6 0 0112 0v1zm0 0h6v-1a6 6 0 00-9-5.197M13 7a4 4 0 11-8 0 4 4 0 018 0z",
  },
  technical: {
    name: "Technical",
    description: "Programming terms, APIs, tools",
    icon: "M10 20l4-16m4 4l4 4-4 4M6 16l-4-4 4-4",
  },
  medical: {
    name: "Medical",
    description: "Medical terminology, medications",
    icon: "M4.318 6.318a4.5 4.5 0 000 6.364L12 20.364l7.682-7.682a4.5 4.5 0 00-6.364-6.364L12 7.636l-1.318-1.318a4.5 4.5 0 00-6.364 0z",
  },
  legal: {
    name: "Legal",
    description: "Legal terms, court terminology",
    icon: "M3 6l3 1m0 0l-3 9a5.002 5.002 0 006.001 0M6 7l3 9M6 7l6-2m6 2l3-1m-3 1l-3 9a5.002 5.002 0 006.001 0M18 7l3 9m-3-9l-6-2m0-2v2m0 16V5m0 16H9m3 0h3",
  },
  business: {
    name: "Business",
    description: "Business terms, acronyms",
    icon: "M21 13.255A23.931 23.931 0 0112 15c-3.183 0-6.22-.62-9-1.745M16 6V4a2 2 0 00-2-2h-4a2 2 0 00-2 2v2m4 6h.01M5 20h14a2 2 0 002-2V8a2 2 0 00-2-2H5a2 2 0 00-2 2v10a2 2 0 002 2z",
  },
  custom: {
    name: "Custom",
    description: "Your own terms and replacements",
    icon: "M11 5H6a2 2 0 00-2 2v11a2 2 0 002 2h11a2 2 0 002-2v-5m-1.414-9.414a2 2 0 112.828 2.828L11.828 15H9v-2.828l8.586-8.586z",
  },
};

export default function Vocabulary({ onBack: _onBack }: Props) {
  const [vocabularySettings, setVocabularySettings] = useState<VocabularySettings>({
    entries: [],
    enabled_categories: [],
  });
  const [categories, setCategories] = useState<string[]>([]);
  const [selectedCategory, setSelectedCategory] = useState<string>("custom");
  const [newTerm, setNewTerm] = useState("");
  const [newReplacement, setNewReplacement] = useState("");
  const [isLoading, setIsLoading] = useState(true);

  useEffect(() => {
    loadData();
  }, []);

  async function loadData() {
    try {
      const [settings, cats] = await Promise.all([
        invoke<VocabularySettings>("get_vocabulary_settings"),
        invoke<string[]>("get_vocabulary_categories"),
      ]);
      setVocabularySettings(settings);
      setCategories(cats);
      setIsLoading(false);
    } catch (e) {
      console.error("Failed to load vocabulary:", e);
      setIsLoading(false);
    }
  }

  async function toggleCategory(category: string) {
    const isEnabled = vocabularySettings.enabled_categories.includes(category);
    try {
      await invoke("toggle_vocabulary_category", { category, enabled: !isEnabled });
      setVocabularySettings((prev) => ({
        ...prev,
        enabled_categories: isEnabled
          ? prev.enabled_categories.filter((c) => c !== category)
          : [...prev.enabled_categories, category],
      }));
    } catch (e) {
      console.error("Failed to toggle category:", e);
    }
  }

  async function loadPreset(category: string) {
    try {
      const presets = await invoke<VocabularyEntry[]>("get_preset_vocabulary", { category });
      if (presets.length === 0) return;

      // Add presets that don't already exist
      const existingTerms = new Set(vocabularySettings.entries.map((e) => e.term.toLowerCase()));
      const newEntries = presets.filter((p) => !existingTerms.has(p.term.toLowerCase()));

      if (newEntries.length > 0) {
        const updated = {
          ...vocabularySettings,
          entries: [...vocabularySettings.entries, ...newEntries],
        };
        await invoke("save_vocabulary_settings", { vocabularySettings: updated });
        setVocabularySettings(updated);
      }
    } catch (e) {
      console.error("Failed to load preset:", e);
    }
  }

  async function addEntry() {
    if (!newTerm.trim()) return;

    const entry: VocabularyEntry = {
      term: newTerm.trim(),
      replacement: newReplacement.trim() || null,
      category: selectedCategory,
      is_user_modified: true,
    };

    try {
      await invoke("add_vocabulary_entry", { entry });
      setVocabularySettings((prev) => ({
        ...prev,
        entries: [...prev.entries, entry],
      }));
      setNewTerm("");
      setNewReplacement("");
    } catch (e) {
      console.error("Failed to add entry:", e);
    }
  }

  async function removeEntry(term: string) {
    try {
      await invoke("remove_vocabulary_entry", { term });
      setVocabularySettings((prev) => ({
        ...prev,
        entries: prev.entries.filter((e) => e.term !== term),
      }));
    } catch (e) {
      console.error("Failed to remove entry:", e);
    }
  }

  const entriesForCategory = vocabularySettings.entries.filter(
    (e) => e.category === selectedCategory
  );

  if (isLoading) {
    return (
      <div className="max-w-4xl mx-auto flex items-center justify-center h-64">
        <div className="animate-spin rounded-full h-8 w-8 border-b-2 border-orange-500"></div>
      </div>
    );
  }

  return (
    <div className="max-w-4xl mx-auto space-y-6">
      {/* Header */}
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-bold text-gray-900">Vocabulary</h1>
          <p className="text-gray-500 mt-1">
            Add custom terms to improve transcription accuracy
          </p>
        </div>
      </div>

      {/* Category Cards */}
      <div className="grid grid-cols-2 md:grid-cols-3 gap-4">
        {categories.map((category) => {
          const info = CATEGORY_LABELS[category] || { name: category, description: "", icon: "" };
          const isEnabled = vocabularySettings.enabled_categories.includes(category);
          const count = vocabularySettings.entries.filter((e) => e.category === category).length;

          return (
            <div
              key={category}
              onClick={() => setSelectedCategory(category)}
              onKeyDown={(e) => {
                if (e.key === "Enter" || e.key === " ") {
                  e.preventDefault();
                  setSelectedCategory(category);
                }
              }}
              role="button"
              tabIndex={0}
              className={`p-4 rounded-xl text-left transition-all cursor-pointer ${
                selectedCategory === category
                  ? "bg-orange-50 border-2 border-orange-500"
                  : "bg-white border-2 border-transparent hover:bg-gray-50 shadow-sm"
              }`}
            >
              <div className="flex items-start justify-between mb-2">
                <div className="w-10 h-10 bg-gray-100 rounded-lg flex items-center justify-center">
                  <svg className="w-5 h-5 text-gray-600" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d={info.icon} />
                  </svg>
                </div>
                <button
                  onClick={(e) => {
                    e.stopPropagation();
                    toggleCategory(category);
                  }}
                  className={`w-10 h-6 rounded-full transition-colors ${
                    isEnabled ? "bg-orange-500" : "bg-gray-300"
                  }`}
                >
                  <div
                    className={`w-4 h-4 bg-white rounded-full shadow transition-transform ${
                      isEnabled ? "translate-x-5" : "translate-x-1"
                    }`}
                  />
                </button>
              </div>
              <h3 className="font-semibold text-gray-900">{info.name}</h3>
              <p className="text-xs text-gray-500 mt-1">{info.description}</p>
              <p className="text-xs text-gray-400 mt-2">{count} terms</p>
            </div>
          );
        })}
      </div>

      {/* Selected Category Content */}
      <div className="bg-white rounded-2xl p-6 shadow-sm">
        <div className="flex items-center justify-between mb-4">
          <h2 className="text-lg font-semibold text-gray-900">
            {CATEGORY_LABELS[selectedCategory]?.name || selectedCategory}
          </h2>
          {selectedCategory !== "people" && selectedCategory !== "custom" && (
            <button
              onClick={() => loadPreset(selectedCategory)}
              className="px-3 py-1.5 text-sm bg-gray-100 text-gray-700 rounded-lg hover:bg-gray-200 transition-colors"
            >
              Load Presets
            </button>
          )}
        </div>

        {/* Add New Entry */}
        <div className="flex gap-3 mb-4">
          <input
            type="text"
            value={newTerm}
            onChange={(e) => setNewTerm(e.target.value)}
            placeholder="Term (e.g., API)"
            className="flex-1 px-4 py-2 border border-gray-200 rounded-xl focus:outline-none focus:ring-2 focus:ring-orange-500 focus:border-transparent"
          />
          <input
            type="text"
            value={newReplacement}
            onChange={(e) => setNewReplacement(e.target.value)}
            placeholder="Replacement (optional)"
            className="flex-1 px-4 py-2 border border-gray-200 rounded-xl focus:outline-none focus:ring-2 focus:ring-orange-500 focus:border-transparent"
          />
          <button
            onClick={addEntry}
            disabled={!newTerm.trim()}
            className="px-4 py-2 bg-orange-500 text-white rounded-xl font-medium hover:bg-orange-600 disabled:opacity-50 disabled:cursor-not-allowed transition-colors"
          >
            Add
          </button>
        </div>

        {/* Entries List */}
        <div className="space-y-2 max-h-64 overflow-y-auto">
          {entriesForCategory.length === 0 ? (
            <p className="text-gray-400 text-center py-8">
              No terms yet. Add one above{selectedCategory !== "people" && selectedCategory !== "custom" ? " or load presets" : ""}.
            </p>
          ) : (
            entriesForCategory.map((entry) => (
              <div
                key={entry.term}
                className="flex items-center justify-between px-4 py-3 bg-gray-50 rounded-xl"
              >
                <div>
                  <span className="font-medium text-gray-900">{entry.term}</span>
                  {entry.replacement && (
                    <span className="text-gray-500 ml-2">→ {entry.replacement}</span>
                  )}
                </div>
                <button
                  onClick={() => removeEntry(entry.term)}
                  className="p-1.5 text-gray-400 hover:text-red-500 hover:bg-red-50 rounded-lg transition-colors"
                >
                  <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M6 18L18 6M6 6l12 12" />
                  </svg>
                </button>
              </div>
            ))
          )}
        </div>
      </div>

      {/* Info Card */}
      <div className="bg-gradient-to-br from-blue-50 to-blue-100 rounded-2xl p-6">
        <div className="flex items-start gap-4">
          <div className="w-12 h-12 bg-white rounded-xl flex items-center justify-center shadow-sm">
            <svg className="w-6 h-6 text-blue-500" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M13 16h-1v-4h-1m1-4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z" />
            </svg>
          </div>
          <div>
            <h4 className="font-semibold text-gray-900 mb-1">How it works</h4>
            <p className="text-sm text-gray-600">
              Terms help Whisper recognize specific words better. Add a replacement to auto-correct
              common transcription errors (e.g., "api" → "API"). Enable categories to include their
              terms in transcription.
            </p>
          </div>
        </div>
      </div>
    </div>
  );
}
