// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { LanguageCatalog } from '../../types';

export const englishSettings = {
  title: 'Settings',
  fields: {
    uiScale: 'UI Scale',
    uiScaleBrowserHint: 'Use your browser\'s zoom: Ctrl + / − / 0 (⌘ on a Mac).',
    mathSize: 'Math Size',
    resultSize: 'Result Size',
    highContrast: 'High Contrast',
    detailedFacts: 'Detailed Facts',
    approximateDigits: 'Approximate digits',
    notation: 'Notation',
    scientificFormat: 'Scientific format',
    powerRootStyle: 'Power / Root Style',
    flattenNestedRootsWhenSafe: 'Flatten Nested Roots When Safe',
    language: 'Language',
    mathNotation: 'Math Notation',
    historyPageNotation: 'History Page Notation',
    outputStyle: 'Output Style',
    historyEnabled: 'History Enabled',
    rememberTabs: 'Remember my open tabs',
    saveCalculatorMemory: 'Save Calculator Memory',
    autosaveMode: 'Autosave Mode',
    autosaveInterval: 'Autosave Interval',
  },
  options: {
    numericNotation: {
      decimal: 'Decimal',
      scientific: 'Scientific',
      auto: 'Auto',
    },
    scientificStyle: {
      times10: '×10^n',
      e: 'e',
    },
    symbolicDisplay: {
      roots: 'Prefer Roots',
      powers: 'Prefer Powers',
      auto: 'Auto',
    },
    mathNotation: {
      rendered: 'Rendered',
      plainText: 'Plain Text',
      latex: 'LaTeX',
    },
    outputStyle: {
      exact: 'EXACT',
      decimal: 'DECIMAL',
      both: 'BOTH',
    },
    calculatorMemoryAutosaveMode: {
      settled: 'After Settled Changes',
      interval: 'Every N Seconds',
    },
  },
  previews: {
    previewInput: 'Preview Input',
    previewOutput: 'Preview Output',
    symbolicSummary: {
      powers: 'Previewing the power-preferred exact form.',
      auto: 'Previewing the default power-leaning exact form while keeping plain roots readable.',
      flattenedRoots: 'Previewing a flattened radical form when it is safe.',
      nestedRoots: 'Previewing a nested-radical form without flattening.',
    },
  },
  help: {
    detailedFacts:
      'Shows the full domain, interval, candidate, and trust checks behind result details.',
    language: 'English is the only installed language for now.',
  },
  actions: {
    resetHistory: 'Reset History',
    resetCalculatorMemory: 'Reset Calculator Memory',
    forgetClosedTabs: 'Forget closed tabs',
  },
} satisfies LanguageCatalog['settings'];
