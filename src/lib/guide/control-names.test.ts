// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { expect, it } from 'vitest';
import { GUIDE_ARTICLES } from './content';
import { censusName, normaliseControlName } from './control-names';
import { GUIDE_CONTROLS } from './controls';

it('names a control without the state the app appends or the numbers it counts', () => {
  expect(normaliseControlName('Line and paragraph spacing: Default')).toBe('Line and paragraph spacing');
  expect(normaliseControlName('Close  Equation 2')).toBe('Close Equation #');
  expect(normaliseControlName('  Solve ')).toBe('Solve');
  expect(normaliseControlName('Restore 12 notebooks')).toBe('Restore # notebooks');
  expect(normaliseControlName('Zoom 1.5×')).toBe('Zoom #×');
});

it('folds names a person wrote into one placeholder, so the control is counted once', () => {
  expect(censusName('tabs', 'tab', 'Graphing 2')).toBe('<tab>');
  expect(censusName('tabs', 'button', 'Open actions for Graphing 2')).toBe('Open actions for <tab>');
  expect(censusName('tabs', 'button', 'Close Equation')).toBe('Close <tab>');
  expect(censusName('tabs', 'menuitem', 'Close others')).toBe('Close others');
  expect(censusName('tabs', 'button', 'New tab')).toBe('New tab');
  expect(censusName('tabs', 'button', 'Graphing 2. Show the open tabs')).toBe('<tab>. Show the open tabs');
  expect(censusName('tabs', 'menuitem', 'Close Graphing 2')).toBe('Close <tab>');
  expect(censusName('tabs', 'menuitem', 'Rename Homework')).toBe('Rename <tab>');
  expect(censusName('tabs', 'menuitem', 'Rename')).toBe('Rename');
  expect(censusName('tabs', 'menuitem', 'Graphing 2')).toBe('<tab>');
  expect(censusName('graphing', 'button', 'Expression list, half open')).toBe('Expression list');
  expect(censusName('graphing', 'button', 'Graph number domain, complex')).toBe('Graph number domain');
  expect(censusName('graphing', 'slider', 'a slider')).toBe('<parameter> slider');
  expect(censusName('graphing', 'button', 'Play a')).toBe('Play <parameter>');
  expect(censusName('graphing', 'spinbutton', 'a step')).toBe('<parameter> step');
  // The Guide's live example shows a Graph tab's own rows (GUIDE8).
  expect(censusName('guide', 'slider', 'a slider')).toBe('<parameter> slider');
  expect(censusName('guide', 'button', 'Play a')).toBe('Play <parameter>');
  expect(censusName('guide', 'textbox', 'Search Guide')).toBe('Search Guide');
  expect(censusName('equation', 'button', 'Stop solving for x')).toBe('Stop solving for <name>');
  expect(censusName('equation', 'button', 'Go to p₁')).toBe('Go to <polynomial>');
  expect(censusName('notebook', 'button', 'Close Notebook outline')).toBe('Close Notebook outline');
  expect(censusName('settings', 'button', 'Add to Bring a point to the middle')).toBe('Add to <action>');
  expect(censusName('settings', 'button', 'Remove Shift + left drag from Move')).toBe('Remove <input> from <action>');
  expect(censusName('graphing', 'button', 'Point (0.72, −1.58, −0.0121373…)')).toBe('Point <coordinates>');
  expect(censusName('settings', 'slider', 'Math Size')).toBe('Math Size');
});

it('leaves out stored records and the Guide’s own entries', () => {
  expect(censusName('history', 'button', 'Dec 4, 2026 1 item')).toBeNull();
  expect(censusName('history', 'button', 'All dates 2 items')).toBe('All dates # items');
  expect(censusName('notebook', 'button', 'Untitled Notebook 0 words · 12/19/2026, 7:41:02 PM')).toBeNull();
  expect(censusName('notebook', 'button', 'Revision 1 initial · 12/19/2026, 7:41:02 PM')).toBeNull();
  expect(censusName('guide', 'button', 'Two ways to make a product zero')).toBeNull();
  expect(censusName('guide', 'button', 'See a complex function In the part “Sets and roots” Graphing')).toBeNull();
  expect(censusName('guide', 'button', 'x Square root You type sqrt Core')).toBeNull();
  expect(censusName('guide', 'button', 'Greek letters')).toBeNull();
  expect(censusName('guide', 'textbox', 'Find a symbol')).toBe('Find a symbol');
  expect(censusName('guide', 'button', 'Copy Input')).toBe('Copy Input');
  expect(censusName('guide', 'button', 'Open in New Tab')).toBe('Open in New Tab');
});

it('keeps the control list well formed: one entry per control, each with a section or a reason', () => {
  const keys = GUIDE_CONTROLS.map(c => `${c.page}|${c.role}|${c.name}`);
  expect(keys.filter((key, i) => keys.indexOf(key) !== i)).toEqual([]);
  for (const control of GUIDE_CONTROLS) expect(Boolean(control.section) !== Boolean(control.reason), control.name).toBe(true);
});

it('maps each control to a section that exists and that names the control', () => {
  const sections = new Map<string, string>(GUIDE_ARTICLES.flatMap(a => a.sections.map(s =>
    [`${a.id}/${s.id}`, [s.title, ...s.paragraphs].join(' ').toLowerCase()] as const)));
  const unexplained = GUIDE_CONTROLS.filter(c => c.section).filter(c => {
    const text = sections.get(c.section!);
    return text === undefined || !text.includes((c.term ?? c.name).toLowerCase());
  }).map(c => `${c.page} ${c.role} "${c.name}" → ${c.section}${c.term ? ` (term "${c.term}")` : ''}`);
  expect(unexplained).toEqual([]);
});
