// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { readFileSync } from 'node:fs';
import path from 'node:path';
import { expect, it } from 'vitest';
import { getGuideArticle } from './content';

/**
 * The Guide's phone-input section against the phone keyboard's own rules (PHONE-KEYBOARD-FIX, on main since #132):
 * touching a field opens the keyboard, a sweep only scrolls, a long press selects and brings up the edit bar. Each
 * rule the section states is checked against the comment and code of the file that implements it, so a change to
 * the keyboard's behaviour points at the paragraph to revise.
 */
const ROOT = path.resolve(import.meta.dirname, '../../..');
const source = (file: string) => readFileSync(path.join(ROOT, file), 'utf8');
const touch = () => {
  const part = getGuideArticle('keyboard')?.sections.find(s => s.id === 'touch');
  if (!part) throw new Error('No Guide section keyboard/touch');
  return part.paragraphs.join(' ');
};

it('says a touch opens the keyboard and a tap elsewhere closes it, as the opening rules do', () => {
  const rules = source('src/lib/virtual-keyboard/phone-keyboard-open.ts');
  expect(rules).toContain('touching a field opens the keyboard');
  expect(rules).toContain('a tap anywhere else closes the keyboard');
  expect(touch()).toContain('Touch a math field to place the cursor. The math keyboard opens with it.');
  expect(touch()).toContain('Tap anywhere outside the field and the keyboard to close it.');
  // The icon is not the way in on a phone any more, and several pages hide it.
  expect(touch()).not.toMatch(/Open the math keyboard with its icon/u);
  expect(getGuideArticle('keyboard')?.summary).not.toMatch(/Tap the keyboard icon/u);
});

it('says a sweep scrolls and a long press selects, as the field\'s touch rules do', () => {
  const rules = source('src/lib/virtual-keyboard/phone-field-swipe.ts');
  expect(rules).toContain('A sweep across a phone\'s math field only scrolls it; selecting takes a long press first');
  expect(touch()).toContain('A sweep only scrolls.');
  expect(touch()).toContain('hold your finger on the field until a small bar appears above it, then drag');
});

it('names the edit bar\'s buttons exactly as the bar draws them', () => {
  const bar = source('src/lib/virtual-keyboard/phone-edit-bar.ts');
  const labels = [...bar.matchAll(/label: '([^']+)'/gu)].map(match => match[1]);
  expect(labels).toEqual(['Cut', 'Copy', 'Paste', 'Select all']);
  expect(touch()).toContain('The bar offers Cut, Copy, Paste and Select all.');
  expect(bar).toContain('with nothing selected it offers Paste and');
  expect(touch()).toContain('With nothing selected it offers Paste and Select all.');
});
