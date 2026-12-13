// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { ReactNode } from 'react';
import {
  EditorAnalysisControlContext,
  type EditorAnalysisControlState,
} from './editor-analysis-control';

export function EditorAnalysisControlProvider({
  value,
  children,
}: {
  value: EditorAnalysisControlState;
  children: ReactNode;
}) {
  return (
    <EditorAnalysisControlContext.Provider value={value}>
      {children}
    </EditorAnalysisControlContext.Provider>
  );
}
