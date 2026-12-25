// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { WorkspaceInstance } from './workspace-instances';
import { GRAPHING_PAGE_WORKSPACE_KIND, NEW_EQUATION_PAGE_WORKSPACE_KIND, NEW_INTEGRATION_PAGE_WORKSPACE_KIND } from './app-page-workspaces';

const record = (value: unknown): Record<string, unknown> => (value && typeof value === 'object' ? value as Record<string, unknown> : {});
const list = (value: unknown): unknown[] => (Array.isArray(value) ? value : []);
const filled = (values: readonly unknown[]) => values.filter((value): value is string => typeof value === 'string' && value.trim() !== '');

/**
 * The formulas a tab holds, in their order, as its card shows them (APP-FRAME1): Equation's rows, Integration's input or
 * the graphs. `null` for a page that has no formulas of its own, which gets no card. Only reads what the tab keeps.
 */
export function workspaceFormulas(instance: Pick<WorkspaceInstance, 'workspaceKind' | 'surfaceState'>): readonly string[] | null {
  const state = record(instance.surfaceState);
  switch (instance.workspaceKind) {
    case NEW_EQUATION_PAGE_WORKSPACE_KIND: return filled(list(state.rows).map((row) => { const { math, main } = record(row); return math ?? main; }));
    case NEW_INTEGRATION_PAGE_WORKSPACE_KIND: return filled([state.source]);
    case GRAPHING_PAGE_WORKSPACE_KIND: return filled(list(record(state.document).items).map((item) => record(record(item).source).sourceLatex));
    default: return null;
  }
}
