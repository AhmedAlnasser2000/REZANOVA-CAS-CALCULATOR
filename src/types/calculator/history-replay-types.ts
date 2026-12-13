// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type {
  MathNotationDisplay,
  NumericNotationMode,
  OutputStyle,
  ScientificNotationStyle,
} from './mode-types';

export type HistoryReplaySnapshotV1 = {
  version: 1;
  ansLatex: string;
  outputStyle: OutputStyle;
  mathNotationDisplay: MathNotationDisplay;
  historyPageNotationMode: MathNotationDisplay;
  symbolicDisplayMode: 'roots' | 'powers' | 'auto';
  flattenNestedRootsWhenSafe: boolean;
  approxDigits: number;
  numericNotationMode: NumericNotationMode;
  scientificNotationStyle: ScientificNotationStyle;
  detailedFactsEnabled: boolean;
};
