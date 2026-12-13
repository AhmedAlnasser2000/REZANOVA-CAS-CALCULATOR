// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { createContext, useContext } from 'react';
import type { MathNotationDisplay } from '../../../types/calculator';
import type { SymbolicDisplayPrefs } from './symbolic-display';

export type MathNotationContextValue = {
  notationMode: MathNotationDisplay;
  displayPrefs?: SymbolicDisplayPrefs;
};

export const mathNotationContext = createContext<MathNotationContextValue>({
  notationMode: 'rendered',
});

export function useMathNotation() {
  return useContext(mathNotationContext);
}
