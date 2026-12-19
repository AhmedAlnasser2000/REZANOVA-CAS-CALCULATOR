// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { NotebookWorkspaceTarget } from '../../../lib/notebook';

export type NotebookToolTarget = {
  id: NotebookWorkspaceTarget;
  label: string;
  live: boolean;
};

export const NOTEBOOK_TOOL_TARGETS: readonly NotebookToolTarget[] = [
  // Calculate is being rebuilt (G1 STRIP1): AppMain refuses it with its notice, so it is offered for authoring only.
  { id: 'calculate', label: 'Calculate', live: false },
  { id: 'equation', label: 'Equation', live: true },
  { id: 'trigonometry', label: 'Trigonometry', live: false },
  { id: 'statistics', label: 'Statistics', live: false },
  { id: 'geometry', label: 'Geometry', live: false },
  { id: 'matrix', label: 'Matrix', live: false },
  { id: 'vector', label: 'Vector', live: false },
  { id: 'table', label: 'Table', live: false },
];

export function canOpenNotebookToolTarget(target: NotebookWorkspaceTarget) {
  return NOTEBOOK_TOOL_TARGETS.some((item) => item.id === target && item.live);
}

export function notebookToolTargetLabel(target: NotebookWorkspaceTarget) {
  return NOTEBOOK_TOOL_TARGETS.find((item) => item.id === target)?.label ?? target;
}
