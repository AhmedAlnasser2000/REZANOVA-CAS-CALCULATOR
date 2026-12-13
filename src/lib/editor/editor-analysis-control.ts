// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { createContext, useContext } from 'react';

export type EditorAnalysisControlState = {
  stopped: boolean;
  generation: number;
  restartEditor?: () => void;
};

export const defaultEditorAnalysisControl: EditorAnalysisControlState = {
  stopped: false,
  generation: 0,
};

export const EditorAnalysisControlContext = createContext<EditorAnalysisControlState>(
  defaultEditorAnalysisControl,
);

export function useEditorAnalysisControl() {
  return useContext(EditorAnalysisControlContext);
}
