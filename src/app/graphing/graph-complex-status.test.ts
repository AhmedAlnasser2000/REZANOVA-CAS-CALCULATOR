// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { describe, expect, it } from 'vitest';
import { messageRoute } from '../../lib/guide/message-route';
import { complexMapStatus, complexStatusLine } from './graph-complex-status';

const cut = { family: 'log', from: { re: 0, im: 0 }, to: { re: -3, im: 0 } };

describe('complexMapStatus (GUIDE7 outside review)', () => {
  it('never counts zero cuts when the branch cuts were not determined', () => {
    const status = complexMapStatus({ analyticity: 'unknown', branchCuts: [] });
    expect(status).toBe('The graph could not determine the branch cuts. A cut may still be present.');
    expect(status).not.toMatch(/0 branch cuts/u);
  });

  it('keeps the cuts it found, as detected, when it could not determine them all', () => {
    expect(complexMapStatus({ analyticity: 'unknown', branchCuts: [cut, cut] }))
      .toBe('The graph could not determine all the branch cuts; 2 detected in view. A cut may still be present.');
  });

  it('names the domain when it calls the map holomorphic', () => {
    expect(complexMapStatus({ analyticity: 'holomorphic', branchCuts: [] })).toBe('holomorphic on its domain; 0 branch cuts in view');
    expect(complexMapStatus({ analyticity: 'holomorphic', branchCuts: [cut] })).toBe('holomorphic on its domain; 1 branch cut in view');
    expect(complexMapStatus({ analyticity: 'non-holomorphic', branchCuts: [] })).toBe('non-holomorphic; 0 branch cuts in view');
  });

  it('routes both undetermined messages to the section on counts and branch geometry', () => {
    for (const branchCuts of [[], [cut]]) {
      expect(messageRoute(complexMapStatus({ analyticity: 'unknown', branchCuts }), 'graphing'))
        .toEqual({ article: 'complex', section: 'counts' });
    }
  });

  it('joins the status and the phase note into one line with one full stop', () => {
    expect(complexStatusLine('holomorphic on its domain; 1 branch cut in view', 'standard cyclic phase'))
      .toBe('holomorphic on its domain; 1 branch cut in view; standard cyclic phase.');
    expect(complexStatusLine('The graph could not determine the branch cuts. A cut may still be present.', 'standard cyclic phase'))
      .toBe('The graph could not determine the branch cuts. A cut may still be present. Standard cyclic phase.');
    expect(complexStatusLine('Enter f(z), w, or a bare z-expression.')).toBe('Enter f(z), w, or a bare z-expression.');
    expect(complexStatusLine('2 loci')).toBe('2 loci.');
  });
});
