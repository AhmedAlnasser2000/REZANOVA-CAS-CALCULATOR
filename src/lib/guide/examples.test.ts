// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { expect, it } from 'vitest';
import { GUIDE_ARTICLES } from './content';
import { exampleRows } from './examples';
import { guideEquationDraft } from '../../app/runtime/guide-examples';
import { localBinding } from '../new-equation/testing/local-binding';
import { automaticTargets } from '../new-equation/bridge';
import { executeEquationWithRust } from '../new-equation/engine-node';
import { problemRecord } from '../new-equation/problem-record';
import { executeIntegrationWithRust } from '../calculus/new-integration/engine-node';
import { DEFAULT_INTEGRATION_LIMITS } from '../calculus/new-integration/types';
import { buildVisibleGraphItem } from '../../app/graphing/graph-document';
import { readIntegrationPresentation } from '../result-contract/integration-presentation';

/** What Integration's Copy LaTeX (or Copy conclusion) button puts on the clipboard. */
const integrationCopyText = (result: ReturnType<typeof executeIntegrationWithRust>) =>
  readIntegrationPresentation(result.document)?.copy() ?? '';

it('gives every published example at least one fragment it must show', () => {
  for (const e of GUIDE_ARTICLES.flatMap(a => a.examples)) expect(e.shows.length, e.id).toBeGreaterThan(0);
});

for (const article of GUIDE_ARTICLES) for (const example of article.examples) {
  it('checks the published input for ' + example.id, () => {
    const { target } = example;
    expect(exampleRows(example).every(s => s.trim())).toBe(true);
    if (target.kind === 'equation') {
      const draft = guideEquationDraft(target);
      const read = localBinding().read(draft.rows);
      if (read.kind !== 'ok') throw Error('Input failed to bind');
      expect(read.problem.blocked).toBe(false);
      expect(read.lowered.refusals).toEqual([]);
      const result = executeEquationWithRust({
        rows: [...read.lowered.rows], input:draft.rows, targets:draft.targets ?? automaticTargets(read.lowered),
        domain:draft.domain, limits:draft.limits, digits:6,
        problem:problemRecord(read.problem,draft.rows,draft.targets,draft.limits,read.build),
      });
      expect(result.document.outcomeKind).toBe('success');
      const checked = result.document.primary;
      expect(checked?.kind === 'equation-outcome' && checked.provenance.verification).toBe(example.status ?? 'independent');
      const answer = result.presentations?.exact?.copyLatex;
      for (const fragment of example.shows) expect(answer).toContain(fragment);
      if (example.id === 'radical' || example.id === 'exclusion') expect(answer).toBe('x = 2');
    } else if (target.kind === 'integration') {
      const result = executeIntegrationWithRust({request:{source:target.source, limits: DEFAULT_INTEGRATION_LIMITS}});
      if (result.document.outcomeKind === 'error') {
        expect(example.shows).toEqual([result.document.title]);
        expect(result.checks).toEqual([]);
      } else {
        expect(result.document.outcomeKind).toBe('success');
        const negative = example.id === 'non-elementary';
        expect(result.document.title).toBe(negative ? 'Verified non-elementary' : 'Verified antiderivative');
        expect(result.checks).toContain(negative
          ? 'Complete negative Laurent-component rational RDE certificate'
          : 'Complete derivative identity');
        const copy = integrationCopyText(result);
        for (const fragment of example.shows) expect(copy, example.id).toContain(fragment);
      }
    } else {
      const items = target.rows.map((sourceLatex,index) => buildVisibleGraphItem({
        itemId: 'g.'+index, sourceLatex, sourceRevision:1,index,
      }));
      expect(items.some(item => item.kind === 'invalid-relation-draft')).toBe(false);
      expect(items.map(item => item.kind)).toEqual(example.shows);
    }
  });
}

it('keeps the declaration roles and guards in the clipboard instructions', async () => {
  const { copyableGuideExampleLatex } = await import('./examples');
  const examples = GUIDE_ARTICLES.flatMap(a => a.examples);
  const copy = (id:string) => copyableGuideExampleLatex(examples.find(e => e.id === id));
  expect(copy('ordered')).toBe('param a,b>0 where a<b\nx^2-(a+b)x+ab=0');
  expect(copy('defined')).toBe('let k=3\nvar x>0\nx^2=k^2');
  expect(copy('physical')).toBe('constant q meaning elementary-charge\nx=2q');
});


it('samples the published real Graphing examples without missing or stopped geometry', async () => {
  const { runGraphSampleRequest } = await import('../graphing/sampling/request');
  const { graphSessionWithExample } = await import('../../app/graphing/graph-examples');
  const { createGraphWorkspaceSessionState } = await import('../../app/graphing/graph-workspace-session');
  const { classifiedGraphItems, graphParameterEnvironment } = await import('../../app/graphing/graph-controller-support');
  for (const article of GUIDE_ARTICLES) for (const e of article.examples) {
    const t=e.target;
    if(t.kind !== 'graph' || t.view === 'complex' || t.dimension === '3d') continue;
    let index=0;
    const state=graphSessionWithExample(createGraphWorkspaceSessionState('guide-test','Example'), {
      id:e.id,title:e.title,description:e.explanation,category:'curves',latex:t.rows,viewport:t.viewport,
    },'replace',()=>`guide-test.item.${++index}`);
    const result=await runGraphSampleRequest({
      version:6,requestId:e.id,workspaceInstanceId:'guide-test',documentId:state.document.documentId,
      revisions:{scene:1,mathematics:1,viewport:1,parameter:1},items:classifiedGraphItems(state.document),
      parameterEnvironment:graphParameterEnvironment(state.document),viewport:state.surface.viewport,
      cssSize:{width:900,height:600},overlays:{unitCircle:false},quality:'settled',
      priority:{dependentItemIds:[]},movement:{panVelocityX:0,panVelocityY:0,zoomRatio:1},
    });
    expect(result.result.status,e.id).toBe('complete');
    expect(result.result.stopReasons,e.id).toEqual([]);
  }
});
