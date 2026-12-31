// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { expect, it } from 'vitest';
import { Silence } from './silence';

const looks = (silence: Silence, count: number) => Array.from({ length: count }, () => silence.look());

it('says once that a page has been silent for eight seconds, and then that it is back', () => {
  const silence = new Silence(8_000, 500);
  silence.beat();
  expect(looks(silence, 15)).not.toContain(true);
  expect(looks(silence, 5)).toEqual([true, false, false, false, false]);
  expect(silence.beat()).toBe(true);
  expect(silence.beat()).toBe(false);
  expect(looks(silence, 16).at(-1)).toBe(true);
});

it('never takes an answering page for a frozen one', () => {
  const silence = new Silence(8_000, 500);
  for (let second = 0; second < 60; second += 1) { expect(silence.beat()).toBe(false); expect(looks(silence, 2)).toEqual([false, false]); }
});

it('does not wait for a page before its first word, or while it is out of sight', () => {
  const silence = new Silence(8_000, 500);
  expect(looks(silence, 40)).not.toContain(true);
  silence.beat(); silence.rest();
  expect(looks(silence, 40)).not.toContain(true);
  expect(silence.beat()).toBe(false);
});
