// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// GUIDE8: reads what Graphing's own SVG renderer drew in the visible Graph tab (the grid, its numbers, the sampled
// geometry and the asymptote layer) and keeps it as picture data: only the picture lists' elements and attributes,
// colours turned into the curve's palette slot, every number rounded to one decimal. The Guide draws pictures from
// this data; e2e/guide8.spec.ts regenerates it and fails when Graphing draws something else.

import type { Page } from '@playwright/test';
import type { GuidePictureData } from '../../src/lib/guide/pictures/types';

/** Graph's standard palette (src/lib/graphing/presentation.ts), in order: its slot is the picture's series. */
const PALETTE: Readonly<Record<string, string>> = {
  '#5598ff': '1', '#59dd88': '2', '#ae68f5': '3', '#ff9b4c': '4', '#52d4d8': '5',
};

export async function extractGuidePicture(page: Page, exampleId: string): Promise<GuidePictureData> {
  return page.evaluate(({ exampleId, palette }) => {
    type Node = { t: string; a?: Record<string, string>; c?: Node[]; s?: string };
    const graph = [...document.querySelectorAll<HTMLElement>('[data-testid="graph-page"]')]
      .find((element) => element.offsetParent !== null);
    const host = graph?.querySelector('.graph-svg-renderer-host');
    const gridSvg = host?.querySelector('svg.graph-svg-grid-canvas');
    const geometrySvg = host?.querySelector('svg.graph-svg-geometry-canvas');
    const numbersSvg = host?.querySelector('svg.graph-svg-numbers-canvas');
    if (!graph || !gridSvg || !geometrySvg || !numbersSvg) throw new Error(`no drawn Graph view for ${exampleId}`);
    const round = (value: string) => value.replace(/-?\d+(?:\.\d+)?(?:e-?\d+)?/gu, (number) => {
      const rounded = Math.round(Number(number) * 10) / 10;
      return String(Object.is(rounded, -0) ? 0 : rounded);
    });
    const shown = (element: Element) => (element as SVGElement).style.display !== 'none';
    // A region is drawn as thousands of small triangles. Its outline (the edges only one triangle uses, chained
    // into loops) covers the same area with the even-odd rule, in a small part of the size.
    const outline = (d: string) => {
      const triangles = [...d.matchAll(/M([^L]+)L([^L]+)L([^Z]+)Z/gu)].map((match) => [match[1]!, match[2]!, match[3]!]
        .map((point) => point.trim()));
      const uses = new Map<string, number>();
      const key = (a: string, b: string) => (a < b ? `${a}|${b}` : `${b}|${a}`);
      for (const [a, b, c] of triangles) for (const [p, q] of [[a!, b!], [b!, c!], [c!, a!]]) uses.set(key(p!, q!), (uses.get(key(p!, q!)) ?? 0) + 1);
      const next = new Map<string, string[]>();
      for (const [edge, count] of uses) {
        if (count !== 1) continue;
        const [p, q] = edge.split('|') as [string, string];
        next.set(p, [...(next.get(p) ?? []), q]); next.set(q, [...(next.get(q) ?? []), p]);
      }
      const used = new Set<string>(); const loops: string[] = [];
      for (const start of next.keys()) {
        let at = start; const loop = [start];
        for (;;) {
          const to = (next.get(at) ?? []).find((candidate) => !used.has(key(at, candidate)));
          if (to === undefined) break;
          used.add(key(at, to)); at = to;
          if (to === start) break;
          loop.push(to);
        }
        if (loop.length > 2) loops.push(`M${loop.join('L')}Z`);
      }
      return loops.join('');
    };
    const series = (colour: string | null) => palette[(colour ?? '').trim().toLowerCase()];
    const attributes = (element: Element, names: readonly string[], extra: Record<string, string | undefined>) => {
      const kept: Record<string, string> = {};
      for (const name of names) {
        const value = element.getAttribute(name);
        if (value !== null) kept[name] = name === 'text-anchor' ? value : round(value);
      }
      for (const [name, value] of Object.entries(extra)) if (value !== undefined) kept[name] = value;
      return kept;
    };
    const grid: Node[] = [...gridSvg.querySelectorAll('.graph-svg-grid path')].filter(shown)
      .filter((element) => (element.getAttribute('d') ?? '') !== '')
      .map((element) => ({ t: 'path', a: attributes(element, ['d'], { 'data-role': `grid-${(element as SVGElement).dataset.gridLine ?? 'major'}` }) }));
    // The number as it was written, before its faint and raised parts were set apart; in reading order, because the page
    // keeps them in the order they came.
    const at = (element: Element, name: string) => Number(element.getAttribute(name));
    const ticks: Node[] = [...numbersSvg.querySelectorAll<SVGTextElement>('.graph-svg-ticks text')].filter(shown)
      .sort((a, b) => at(a, 'y') - at(b, 'y') || at(a, 'x') - at(b, 'x')).map((element) => ({
      t: 'text', a: attributes(element, ['x', 'y'], { 'data-role': 'tick' }), s: element.dataset.written?.split('|')[0] ?? '',
    }));
    const geometry = geometrySvg.querySelector('.graph-svg-sampled-geometry');
    const transform = geometry?.getAttribute('transform')?.replace(/-?\d+(?:\.\d+)?(?:e-?\d+)?/gu,
      (number) => String(Math.round(Number(number) * 1000) / 1000 || 0));
    const drawn: Node[] = [
      ...[...(geometry?.querySelectorAll('.graph-svg-regions path') ?? [])].filter(shown).map((element) => ({
        t: 'path', a: {
          d: round(outline(element.getAttribute('d') ?? '')), 'fill-rule': 'evenodd',
          ...attributes(element, ['fill-opacity'], { 'data-role': 'region', 'data-series': series(element.getAttribute('fill')) }),
        },
      })),
      ...[...(geometry?.querySelectorAll('.graph-svg-paths path') ?? [])].filter(shown).map((element) => ({
        t: 'path', a: attributes(element, ['d', 'stroke-dasharray'], { 'data-role': 'curve', 'data-series': series(element.getAttribute('stroke')) }),
      })),
      ...[...(geometry?.querySelectorAll('.graph-svg-points circle') ?? [])].filter(shown).map((element) => ({
        t: 'circle', a: attributes(element, ['cx', 'cy', 'r'], {
          'data-role': (element as SVGElement).dataset.marker === 'open' ? 'point-open' : 'point',
          'data-series': series(element.getAttribute('stroke')),
        }),
      })),
    ];
    const asymptotes: Node[] = [...graph.querySelectorAll('svg.graph-ptx-asymptotes > *')].filter(shown).map((element) => (
      element.tagName === 'line'
        ? { t: 'line', a: attributes(element, ['x1', 'y1', 'x2', 'y2'], { 'data-role': 'asymptote', 'data-series': series(element.getAttribute('stroke')) }) }
        : { t: 'text', a: attributes(element, ['x', 'y', 'text-anchor'], { 'data-role': 'asymptote-label' }), s: element.textContent ?? '' }));
    const nodes: Node[] = [
      { t: 'g', c: grid },
      { t: 'g', ...(transform ? { a: { transform } } : {}), c: drawn },
      { t: 'g', c: ticks },
      ...(asymptotes.length > 0 ? [{ t: 'g', c: asymptotes }] : []),
    ];
    return { exampleId, viewBox: round(gridSvg.getAttribute('viewBox') ?? '0 0 1 1'), nodes } as GuidePictureData;
  }, { exampleId, palette: PALETTE });
}
