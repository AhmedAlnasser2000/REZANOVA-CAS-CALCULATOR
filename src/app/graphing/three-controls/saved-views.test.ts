// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import type { GraphCameraStateV1 } from '../../../lib/graphing';
import { SavedViews } from './saved-views';

const at = (x: number): GraphCameraStateV1 => ({ version: 1, projection: 'perspective', orientation: 'free', position: { x, y: -10, z: 8 }, target: { x: 0, y: 0, z: 0 },
  up: { x: 0, y: 0, z: 1 }, perspectiveFovDegrees: 45, orthographicScale: 12 });

describe('views that come back with the saved graph', () => {
  it('knows every view it sent, however many are on their way and whichever the page skips', () => {
    const views = new SavedViews(at(0)); for (const x of [1, 2, 3, 4]) views.send(at(x));
    expect([at(0), at(1), at(3), at(3), at(4)].map((view) => views.isNews(view))).toEqual([false, false, false, false, false]);
  });

  it('takes a view from elsewhere for news, once', () => {
    const views = new SavedViews(at(0)); expect(views.isNews(at(9))).toBe(true); expect(views.isNews(at(9))).toBe(false); views.send(at(1)); expect(views.isNews(at(9))).toBe(false); expect(views.isNews(at(5))).toBe(true);
  });

  it('takes an undo to a view that was once its own for news', () => {
    const views = new SavedViews(at(0)); views.send(at(1)); views.isNews(at(1)); views.send(at(2)); views.isNews(at(2)); expect(views.isNews(at(1))).toBe(true); expect(views.isNews(at(0))).toBe(true);
    // And to the view before one that never arrived.
    views.send(at(3)); expect(views.isNews(at(1))).toBe(true); expect(views.isNews(at(3))).toBe(true);
  });
});
