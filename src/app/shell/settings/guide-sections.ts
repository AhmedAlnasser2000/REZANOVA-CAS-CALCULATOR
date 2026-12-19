// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/** The Guide section that explains each Settings category (GUIDE6). `src/lib/guide/guide6.test.ts` checks each. */
export const SETTINGS_GUIDE_SECTIONS = {
  general: { article: 'settings', section: 'general' },
  display: { article: 'settings', section: 'display' },
  math: { article: 'settings', section: 'math' },
  runtime: { article: 'settings', section: 'memory' },
  notebook: { article: 'notebook-settings', section: 'view' },
  equation: { article: 'equation-help', section: 'repair' },
  graphing: { article: 'graph-help', section: 'graphics' },
  privacy: { article: 'settings', section: 'privacy' },
  language: { article: 'settings', section: 'language' },
} as const satisfies Record<string, { article: string; section: string }>;
