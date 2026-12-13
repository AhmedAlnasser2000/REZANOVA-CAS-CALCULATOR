// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import assert from 'node:assert/strict';
import test from 'node:test';
import { ciede2000, srgbToLab } from './ciede2000.mjs';

// Sharma, Wu and Dalal (2005), Table 1: pairs of CIELAB colours and their ΔE00.
const PAIRS = [
  [[50, 2.6772, -79.7751], [50, 0, -82.7485], 2.0425],
  [[50, 3.1571, -77.2803], [50, 0, -82.7485], 2.8615],
  [[50, 2.8361, -74.02], [50, 0, -82.7485], 3.4412],
  [[50, -1.3802, -84.2814], [50, 0, -82.7485], 1.0],
  [[50, 0, 0], [50, -1, 2], 2.3669],
  [[50, 2.49, -0.001], [50, -2.49, 0.0009], 7.1792],
  [[50, 2.49, -0.001], [50, -2.49, 0.0011], 7.2195],
  [[50, 2.5, 0], [73, 25, -18], 27.1492],
  [[50, 2.5, 0], [61, -5, 29], 22.8977],
  [[60.2574, -34.0099, 36.2677], [60.4626, -34.1751, 39.4387], 1.2644],
  [[63.0109, -31.0961, -5.8663], [62.8187, -29.7946, -4.0864], 1.263],
  [[22.7233, 20.0904, -46.694], [23.0331, 14.973, -42.5619], 2.0373],
  [[90.9257, -0.5406, -0.9208], [88.6381, -0.8985, -0.7239], 1.5381],
  [[2.0776, 0.0795, -1.135], [0.9033, -0.0636, -0.5514], 0.9082],
];

test('matches the published CIEDE2000 test pairs', () => {
  for (const [a, b, want] of PAIRS) {
    assert.ok(Math.abs(ciede2000(a, b) - want) < 1e-4, `${a} vs ${b}: ${ciede2000(a, b)} != ${want}`);
    assert.ok(Math.abs(ciede2000(b, a) - want) < 1e-4, 'symmetric');
  }
});

test('converts sRGB white, black and mid grey to CIELAB', () => {
  const near = (x, y) => Math.abs(x - y) < 0.01;
  const [L, a, b] = srgbToLab(255, 255, 255);
  assert.ok(near(L, 100) && near(a, 0) && near(b, 0), `white ${L} ${a} ${b}`);
  assert.deepEqual(srgbToLab(0, 0, 0).map((v) => Math.round(v * 1000) / 1000), [0, 0, 0]);
  assert.ok(near(srgbToLab(119, 119, 119)[0], 50.03), 'mid grey');
  assert.equal(ciede2000(srgbToLab(10, 20, 30), srgbToLab(10, 20, 30)), 0);
});
