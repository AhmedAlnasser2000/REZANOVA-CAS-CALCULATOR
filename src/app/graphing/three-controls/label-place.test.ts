// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import { placeBeside } from './label-place';

const label = { width: 180, height: 30 }; const picture = { width: 340, height: 230 };

describe('where the label of a point goes', () => {
  it('stands above and to the right, inside the picture', () => {
    expect(placeBeside({ x: 100, y: 150 }, label, picture, [])).toEqual({ left: 114, top: 110 });
    expect(placeBeside({ x: 300, y: 150 }, label, picture, [])).toEqual({ left: 152, top: 110 });
  });

  it('goes to another corner when a control or the point itself is there', () => {
    // At the top there is no room above, and the label must not cover its own point.
    expect(placeBeside({ x: 100, y: 12 }, label, picture, [])).toEqual({ left: 114, top: 8 });
    expect(placeBeside({ x: 330, y: 12 }, label, picture, [])).toEqual({ left: 136, top: 8 }); expect(placeBeside({ x: 170, y: 12 }, { width: 300, height: 30 }, picture, [])).toEqual({ left: 32, top: 22 });
    const buttons = { left: 200, top: 60, right: 340, bottom: 170 }; expect(placeBeside({ x: 100, y: 150 }, label, picture, [buttons])).toEqual({ left: 8, top: 110 });
    const corner = { left: 0, top: 60, right: 340, bottom: 150 }; expect(placeBeside({ x: 100, y: 150 }, label, picture, [corner])).toEqual({ left: 114, top: 160 });
  });

  it('covers as little as it can when no corner is free', () => {
    const all = { left: 0, top: 0, right: 340, bottom: 230 }; const more = { left: 114, top: 110, right: 294, bottom: 140 };
    expect(placeBeside({ x: 100, y: 150 }, label, picture, [all, more])).toEqual({ left: 114, top: 160 });
  });
});
