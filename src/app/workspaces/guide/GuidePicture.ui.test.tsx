// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import type { GuidePictureData } from '../../../lib/guide/pictures/types';
import { GuidePicture } from './GuidePicture';

const picture = (nodes: unknown[]): GuidePictureData => ({ exampleId: 'test', viewBox: '0 0 100 50', nodes } as GuidePictureData);

describe('GuidePicture (GUIDE8)', () => {
  it('draws stored nodes as SVG, colouring a series and a role by class, never by a stored colour', () => {
    const { container } = render(<GuidePicture alt="A curve" data={picture([
      { t: 'g', c: [
        { t: 'path', a: { d: 'M0 0L10 10', 'data-role': 'curve', 'data-series': '1', 'stroke-dasharray': '8 6' } },
        { t: 'text', a: { x: '4', y: '9', 'data-role': 'tick', 'text-anchor': 'end' }, s: '−2' },
      ] },
    ])} />);
    const path = container.querySelector('path')!;
    expect(path).toHaveAttribute('d', 'M0 0L10 10');
    expect(path).toHaveClass('guide-picture-curve', 'guide-picture-series-1');
    expect(path).toHaveAttribute('stroke-dasharray', '8 6');
    expect(path).not.toHaveAttribute('data-series');
    expect(container.querySelector('text')).toHaveTextContent('−2');
    expect(container.querySelector('text')).toHaveAttribute('text-anchor', 'end');
  });

  it('refuses anything outside its lists: script, foreignObject and style elements, and style, on* and href attributes', () => {
    const { container } = render(<GuidePicture alt="Refused" data={picture([
      { t: 'script', s: 'alert(1)' },
      { t: 'foreignObject', c: [{ t: 'path', a: { d: 'M0 0' } }] },
      { t: 'style', s: 'path { fill: red }' },
      { t: 'path', a: { d: 'M1 1', style: 'fill:red', onload: 'alert(1)', href: 'javascript:alert(1)', fill: '#ff0000' } },
      { t: 'path', a: { d: 'javascript:alert(1)' } },
      { t: 'path', a: { d: 'M2 2', 'data-series': '9', 'data-role': 'evil' } },
    ])} />);
    expect(container.querySelector('script, foreignObject, style')).toBeNull();
    const paths = [...container.querySelectorAll('path')];
    expect(paths.map((path) => path.getAttribute('d'))).toEqual(['M1 1', null, 'M2 2']);
    for (const name of ['style', 'onload', 'href', 'fill']) expect(paths[0]).not.toHaveAttribute(name);
    expect(paths[2]!.getAttribute('class') ?? '').not.toMatch(/series-9|evil/u);
  });

  it('is an image with the given text alternative', () => {
    render(<GuidePicture alt="Three points at (−1, 1), (0, 0) and (1, 1)" data={picture([])} />);
    const image = screen.getByRole('img', { name: 'Three points at (−1, 1), (0, 0) and (1, 1)' });
    expect(image.tagName.toLowerCase()).toBe('svg');
    expect(image).toHaveAttribute('viewBox', '0 0 100 50');
  });
});
