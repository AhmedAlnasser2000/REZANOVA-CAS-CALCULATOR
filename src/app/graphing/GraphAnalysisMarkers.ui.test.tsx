// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import type { GraphAnalysisEvidenceV1, GraphPinnedAnnotationV2 } from '../../lib/graphing';
import { GraphAnalysisMarkers, GraphAnalyzeOverlay } from './GraphAnalyzeOverlay';

const at = (annotationId: string, feature: string, x: number, y: number) => ({ annotationId, feature, coordinates: { x: { kind: 'approximate', value: x }, y: { kind: 'approximate', value: y } } }) as unknown as GraphPinnedAnnotationV2;
const viewport = { xMin: -4, xMax: 4, yMin: -2, yMax: 2 } as Parameters<typeof GraphAnalysisMarkers>[0]['viewport'];

describe('the markers of Analyze', () => {
  const pinned = [at('real', 'root', 2, 0), at('complex', 'complex-zero', 0, 1), at('outside', 'root', 9, 0)];
  const places = (planes: readonly ('real' | 'complex')[]) => {
    const { container } = render(<GraphAnalysisMarkers pinned={pinned} planes={planes} preview={null} viewport={viewport} />);
    return [...container.querySelectorAll<HTMLElement>('.graph-analysis-marker')].map((mark) => [mark.parentElement!.className.split(' is-')[1], mark.style.left, mark.style.top]);
  };
  it('stand on the picture their finding belongs to', () => {
    expect(places(['real', 'complex'])).toEqual([['real', '75%', '50%'], ['complex', '50%', '25%']]);
    expect(places(['real'])).toEqual([['real', '75%', '50%']]);
    expect(places(['complex'])).toEqual([['complex', '50%', '25%']]);
  });
  it('are not drawn where no flat picture shows them', () => { expect(places([])).toEqual([]); });
});

describe('the cards of a complex map', () => {
  it('say how often a zero counts, and give the totals without buttons that have no point to go to', () => {
    const finding = (evidenceId: string, more: object) => ({ evidenceId, feature: 'complex-zero', level: 'interval-proved', itemIds: ['map'], conditions: [], basis: { source: 'numeric-validator' }, ...more }) as unknown as GraphAnalysisEvidenceV1;
    const nothing = () => {};
    render(<GraphAnalyzeOverlay activeTab="features" assumptions={[]} complexSolve hasSelection message="" pinned={[]} selectedLatex="f" state="ready"
      onAddAssumption={() => true} onClose={nothing} onPin={nothing} onPreview={nothing} onRecenter={nothing} onRemoveAssumption={nothing} onTabChange={nothing}
      analysis={[finding('zero', { coordinates: { x: { kind: 'approximate', value: 1.5, errorBound: 0 }, y: { kind: 'approximate', value: 0, errorBound: 0 } }, detail: { multiplicity: 3 } }),
        finding('count', { detail: { counted: { zeros: 3, poles: 1 } } })]} />);
    expect(screen.getByText('multiplicity 3')).toBeInTheDocument();
    const total = screen.getByText('3 zeros and 1 pole in this view').closest('article')!;
    expect(total).toHaveTextContent('counted with multiplicity');
    expect(total.querySelector('button')).toBeNull();
    expect(screen.getAllByRole('button', { name: 'Recenter' })).toHaveLength(1);
  });
});
