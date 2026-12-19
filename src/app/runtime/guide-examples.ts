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
    const { createGraphWorkspaceSessionState } = await import('../graphing/graph-workspace-session');
    const { graphSessionWithExample } = await import('../graphing/graph-examples');
    tabs.openGraphTab((id, title) => {
      let i = 0;
      return graphSessionWithExample(createGraphWorkspaceSessionState(id,title), {
        id: example.id, title: example.title, description: example.explanation, category:'curves',
        latex: target.rows, view:target.view, dimension:target.dimension, viewport:target.viewport,
      }, 'replace', () => id + '.item.' + ++i);
    });
  }
}
