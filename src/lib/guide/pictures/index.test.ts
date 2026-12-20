// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { readFileSync, statSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { GUIDE_ARTICLES } from '../content';
import { GUIDE_PICTURE_ALT, GUIDE_PICTURE_IDS, loadGuidePicture, parseGuidePicture } from './index';
import { guidePictureAttributeAllowed, guidePictureTagAllowed, type GuidePictureNode } from './types';

const file = (id: string) => new URL(`./${id}.picture.json`, import.meta.url);

function refused(nodes: readonly GuidePictureNode[], path = ''): string[] {
  return nodes.flatMap((node, index) => {
    const at = `${path}/${index}:${node.t}`;
    return [
      ...(guidePictureTagAllowed(node.t) ? [] : [at]),
      ...Object.entries(node.a ?? {}).filter(([name, value]) => !guidePictureAttributeAllowed(name, value)).map(([name]) => `${at}@${name}`),
      ...refused(node.c ?? [], at),
    ];
  });
}

describe('the Guide graph pictures (GUIDE8)', () => {
  it('has one picture for each 2D graph example, each with a text alternative', () => {
    const graphExamples = GUIDE_ARTICLES.flatMap((article) => article.examples)
      .filter((example) => example.target.kind === 'graph' && !example.target.view && example.target.dimension !== '3d')
      .map((example) => example.id);
    expect([...GUIDE_PICTURE_IDS].sort()).toEqual([...new Set(graphExamples)].sort());
    for (const id of GUIDE_PICTURE_IDS) expect(GUIDE_PICTURE_ALT[id].length, id).toBeGreaterThan(20);
  });

  it('keeps each picture small: under 60 KB', () => {
    for (const id of GUIDE_PICTURE_IDS) expect(statSync(file(id)).size, id).toBeLessThan(60 * 1024);
  });

  it('stores only allowed elements and attributes, and no colour', () => {
    for (const id of GUIDE_PICTURE_IDS) {
      const text = readFileSync(file(id), 'utf8');
      const data = parseGuidePicture(JSON.parse(text), id);
      expect(data, id).not.toBeNull();
      expect(refused(data!.nodes), id).toEqual([]);
      expect(text, id).not.toMatch(/#[0-9a-f]{3,8}\b|rgba?\(|hsl/iu);
    }
  });

  it('loads a picture through its own import, and nothing for an example without one', async () => {
    expect((await loadGuidePicture('parabola'))?.exampleId).toBe('parabola');
    expect(await loadGuidePicture('wave')).toBeNull();
    expect(parseGuidePicture({ exampleId: 'rose', viewBox: '0 0 1 1', nodes: [] }, 'parabola')).toBeNull();
    expect(parseGuidePicture({ exampleId: 'rose', viewBox: '0 0 1 1', nodes: [{ t: 'path', a: { d: 1 } }] }, 'rose')).toBeNull();
  });
});
