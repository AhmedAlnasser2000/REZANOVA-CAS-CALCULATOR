// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { GuideExample } from '../../types/calculator';
import { blankEquationDraft } from './new-equation-drafts';
import type { useWorkspaceInstancesRuntime } from './useWorkspaceInstancesRuntime';

export function guideEquationDraft(target: Extract<GuideExample['target'], {kind:'equation'}>) {
  return {
    ...blankEquationDraft(),
    rows: [...(target.declarations ?? []).map(row => ({...row})), ...target.rows.map(math => ({ math }))],
    targets: target.unknowns ? [...target.unknowns] : null,
    domain: target.domain ?? 'real',
  };
}

export async function launchGuideExample(example: GuideExample, tabs: ReturnType<typeof useWorkspaceInstancesRuntime>,
  openIntegration: (source: string) => void) {
  const target = example.target;
  if (target.kind === 'equation') {
    tabs.createNewEquationTabs([{ title: example.title, state: guideEquationDraft(target) }]);
  } else if (target.kind === 'integration') {
    openIntegration(target.source);
  } else {
    const { guideExampleGraphSession } = await import('../workspaces/guide/live-graph-session');
    tabs.openGraphTab((id, title) => guideExampleGraphSession(example, id, title));
  }
}
