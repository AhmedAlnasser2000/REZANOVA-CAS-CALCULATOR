// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { useMemo, type ReactNode } from 'react';
import type { MathNotationDisplay } from '../types/calculator';
import type { SymbolicDisplayPrefs } from '../lib/display/symbolic-display';
import { mathNotationContext } from '../lib/display/math-notation-context';

type MathNotationProviderProps = {
  notationMode: MathNotationDisplay;
  displayPrefs?: SymbolicDisplayPrefs;
  children: ReactNode;
};

export function MathNotationProvider({
  notationMode,
  displayPrefs,
  children,
}: MathNotationProviderProps) {
  // One value while the settings stay: a new object at every render of the app drew every formula on the page again
  // (0.7 s for an answer of 512 rows, EQUATION-TIDY2 part 5).
  const value = useMemo(() => ({ notationMode, displayPrefs }), [notationMode, displayPrefs]);
  return (
    <mathNotationContext.Provider value={value}>
      {children}
    </mathNotationContext.Provider>
  );
}
