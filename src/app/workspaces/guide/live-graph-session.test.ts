// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { afterEach, describe, expect, it } from 'vitest';
import { getGuideArticle } from '../../../lib/guide/content';
import type { GuideExample } from '../../../types/calculator';
import { buildVisibleGraphItem, graphItemSourceLatex } from '../../graphing/graph-document';
import type { GraphWorkspaceSessionStateV7 } from '../../graphing/graph-workspace-session';
import { guideLiveGraphSession, liveSessionForTab } from './live-graph-session';
import { GUIDE_LIVE_EXAMPLE_IDS, guideLiveStore } from './live-graph-store';

const parabola = getGuideArticle('graph')!.examples.find((example) => example.id === 'parabola') as GuideExample;
const fresh = () => guideLiveGraphSession(parabola);

/** The reader drags a to 3 and edits the curve's row. */
function edited(session: GraphWorkspaceSessionStateV7): GraphWorkspaceSessionStateV7 {
  const [parameter, curve] = session.document.items;
  if (parameter?.kind !== 'parameter' || !curve || curve.kind === 'note') throw new Error('unexpected rows');
  return {
    ...session,
    document: {
      ...session.document,
      items: [
        { ...parameter, parameter: { ...parameter.parameter, value: 3 } },
        buildVisibleGraphItem({ itemId: curve.itemId, sourceLatex: 'y=x^2+ax+2', sourceRevision: 2, index: 1, previous: curve }),
      ],
    },
  };
}

describe('the Guide live graph session (GUIDE8)', () => {
  afterEach(() => guideLiveStore.clear());

  it('makes only the parabola live', () => {
    expect(GUIDE_LIVE_EXAMPLE_IDS).toEqual(['parabola']);
  });

  it('holds the example: its own instance, a parameter a at 2 and the relation, and the example viewport', () => {
    const session = fresh();
    expect(session.document.documentId).toBe('graph-document.guide.live.parabola');
    expect(session.document.items).toHaveLength(2);
    const [parameter, curve] = session.document.items;
    expect(parameter?.kind).toBe('parameter');
    expect(parameter?.kind === 'parameter' && parameter.parameter.symbol).toBe('a');
    expect(parameter?.kind === 'parameter' && parameter.parameter.value).toBe(2);
    expect(curve?.kind).toBe('relation');
    expect(session.document.items.every((item) => item.itemId.startsWith('guide.live.parabola.item.'))).toBe(true);
    expect(session.surface.viewport).toMatchObject({ xMin: -5, xMax: 5, yMin: -3, yMax: 6 });
    expect(session.surface.viewPolicy).toEqual({ mode: 'real' });
    expect(session.surface.panes.real.dimension).toBe('2d');
  });

  it('keeps the reader\'s edits: starting the same example again returns them', () => {
    const started = guideLiveStore.start('parabola', fresh);
    expect(guideLiveStore.active()).toBe('parabola');
    guideLiveStore.set('parabola', edited(started));
    const again = guideLiveStore.start('parabola', fresh);
    expect(again.document.items[0]?.kind === 'parameter' && again.document.items[0].parameter.value).toBe(3);
    expect(guideLiveStore.get('parabola')).toBe(again);
  });

  it('resets to a = 2 and the example rows', () => {
    guideLiveStore.set('parabola', edited(guideLiveStore.start('parabola', fresh)));
    const reset = guideLiveStore.reset('parabola', fresh);
    expect(reset.document.items[0]?.kind === 'parameter' && reset.document.items[0].parameter.value).toBe(2);
    expect(graphItemSourceLatex(reset.document.items[1]!)).toBe('y=x^2+ax+1');
    expect(guideLiveStore.get('parabola')).toBe(reset);
  });

  it('runs one example at a time: starting another closes the first and keeps its edits', () => {
    guideLiveStore.set('parabola', edited(guideLiveStore.start('parabola', fresh)));
    guideLiveStore.start('rose', fresh);
    expect(guideLiveStore.active()).toBe('rose');
    const kept = guideLiveStore.get('parabola');
    expect(kept?.document.items[0]?.kind === 'parameter' && kept.document.items[0].parameter.value).toBe(3);
  });

  it('closes without losing edits, and clears everything when the Guide closes', () => {
    guideLiveStore.set('parabola', edited(guideLiveStore.start('parabola', fresh)));
    guideLiveStore.close('parabola');
    expect(guideLiveStore.active()).toBeNull();
    expect(guideLiveStore.get('parabola')).toBeDefined();
    guideLiveStore.clear();
    expect(guideLiveStore.get('parabola')).toBeUndefined();
    expect(guideLiveStore.active()).toBeNull();
  });

  it('carries the current rows, a and the view into a new tab, under the tab\'s own ids', () => {
    const session = edited(fresh());
    const tab = liveSessionForTab(session, 'graphing.7', 'From two crossings to one touch');
    expect(tab.document.documentId).toBe('graph-document.graphing.7');
    expect(tab.document.title).toBe('From two crossings to one touch');
    expect(tab.document.items.map((item) => item.itemId)).toEqual(['graphing.7.item.1', 'graphing.7.item.2']);
    const [parameter, curve] = tab.document.items;
    expect(parameter?.kind === 'parameter' && parameter.parameter.value).toBe(3);
    expect(graphItemSourceLatex(curve!)).toBe('y=x^2+ax+2');
    expect(tab.surface.viewport).toMatchObject({ xMin: -5, xMax: 5, yMin: -3, yMax: 6 });
    // The tab owns a copy: changing it never reaches the Guide's session.
    expect(tab.document.items[0]).not.toBe(session.document.items[0]);
  });
});
