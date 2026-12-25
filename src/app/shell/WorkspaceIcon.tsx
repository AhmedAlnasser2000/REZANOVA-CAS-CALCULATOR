// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { BookOpen, ChartSpline, History, NotebookPen, Settings, type LucideIcon } from 'lucide-react';
import type { ReactNode } from 'react';
import type { AppPageWorkspaceKind } from '../runtime/app-page-workspaces';

/** Our own marks, on the icon set's 24-unit grid and with its line: x= for Equation and ∫ for Integration. */
const OWN: Partial<Record<AppPageWorkspaceKind, ReactNode>> = {
  'new-equation': <path d="M1.5 6.5l8 11M9.5 6.5l-8 11M13.5 9.5h9M13.5 14.5h9" />,
  'new-integration': <path d="M17 4.6c-.5-1-1.3-1.6-2.3-1.6-1.7 0-2.3 1.4-2.5 3.2L10.800 17.800C10.600 19.600 10 21 8.300 21 7.300 21 6.500 20.400 6 19.400" />,
};
const FROM_SET: Partial<Record<AppPageWorkspaceKind, LucideIcon>> = {
  graphing: ChartSpline, notebook: NotebookPen, 'guide-page': BookOpen, history: History, settings: Settings,
};

/** The coloured mark of a workspace, the same on its tab and in every menu. */
export function WorkspaceIcon({ kind, size = 16 }: { kind: AppPageWorkspaceKind; size?: number }) {
  const Icon = FROM_SET[kind];
  return <span aria-hidden="true" className="workspace-icon" data-kind={kind}>
    {Icon ? <Icon size={size} strokeWidth={2.2} /> : <svg fill="none" height={size} stroke="currentColor" strokeLinecap="round" strokeLinejoin="round" strokeWidth={2.2} viewBox="0 0 24 24" width={size}>{OWN[kind]}</svg>}
  </span>;
}
