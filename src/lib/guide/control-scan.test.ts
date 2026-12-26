// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { expect, it } from 'vitest';
import { GUIDE_ARTICLES } from './content';
import { normaliseControlName } from './control-names';
import { scanLabels } from './control-scan';
import { CONTROL_SCAN_EXCEPTIONS, CONTROLS_ELSEWHERE, GUIDE_CONTROLS, UNRENDERED_SOURCES } from './controls';

it('reads written labels and skips the ones built at run time', () => {
  const source = `
    <button type="button" aria-label="Close Notebook File" onClick={close}>×</button>
    <button title="Export portable Notebook">Save portable Notebook</button>
    <button onClick={go}>
      Open saved problem
    </button>
    <button aria-label={\`Decrease \${label}\`}>-</button>
    <span title={hint}>{hint}</span>
    <a href="#x">Read more</a>
    <option value="a4">A4</option>
    <button>{view.running ? 'Restart' : 'Solve'}</button>`;
  expect(scanLabels(source).sort()).toEqual([
    'A4', 'Close Notebook File', 'Export portable Notebook', 'Open saved problem', 'Read more', 'Save portable Notebook',
  ]);
});

it('reads the entries of the app’s own dropdown, and no other pairs of a value and a label', () => {
  const entries = "const WIDTHS = [{ value: 'thin', label: 'Thin' }, { value: 'strong', label: 'Strong' }] as const;";
  expect(scanLabels(`${entries}\n<Dropdown aria-label="Curve width" options={WIDTHS} />`).sort()).toEqual(['Curve width', 'Strong', 'Thin']);
  expect(scanLabels(entries)).toEqual([]);
});

it('reads labels on controls only, not on regions', () => {
  const source = `
    <section aria-label="Answer" className="ne-panel">x</section>
    <nav aria-label="Notebook File sections">x</nav>
    <span title={hint}>note</span>
    <span className="note" title="A tooltip on text">note</span>
    <div role="button" aria-label="Drag section" tabIndex={0} />
    <input aria-label="Section title" value={title} />
    <select aria-label="Paper size">{options}</select>
    <IconButton aria-label="Close outline" onClick={() => close()} />
    <SettingsSection title="Appearance" eyebrow="Display">x</SettingsSection>`;
  expect(scanLabels(source).sort()).toEqual(['Close outline', 'Drag section', 'Paper size', 'Section title']);
});

const sourceFiles = execFileSync('git', ['ls-files', 'src/app', 'src/components', 'src/AppMain.tsx'], { encoding: 'utf8' })
  .trim().split('\n').filter(file => /\.tsx?$/u.test(file) && !/\.test\./u.test(file));
const unrendered = new Set(UNRENDERED_SOURCES.map(source => source.file));
const written = new Map<string, string>();
for (const file of sourceFiles.filter(file => !unrendered.has(file))) for (const label of scanLabels(readFileSync(file, 'utf8'))) {
  const name = normaliseControlName(label).toLowerCase();
  if (!written.has(name)) written.set(name, file);
}
const lower = (name: string) => name.toLowerCase();

it('finds every written control label in the census list, the elsewhere list or the exceptions', () => {
  const known = new Set([...GUIDE_CONTROLS, ...CONTROLS_ELSEWHERE, ...CONTROL_SCAN_EXCEPTIONS].map(c => lower(c.name)));
  expect([...written].filter(([name]) => !known.has(name)).map(([name, file]) => `${name} (${file})`)).toEqual([]);
});

it('keeps no stale entry: every elsewhere control and exception is still written in the code', () => {
  expect([...CONTROLS_ELSEWHERE, ...CONTROL_SCAN_EXCEPTIONS].map(c => c.name).filter(name => !written.has(lower(name))))
    .toEqual([]);
});

it('maps each control reached elsewhere to a section that names it', () => {
  const sections = new Map<string, string>(GUIDE_ARTICLES.flatMap(a => a.sections.map(s =>
    [`${a.id}/${s.id}`, [s.title, ...s.paragraphs].join(' ').toLowerCase()] as const)));
  expect(CONTROLS_ELSEWHERE.filter(c => !sections.get(c.section)?.includes(lower(c.term ?? c.name)))
    .map(c => `"${c.name}" (${c.where}) → ${c.section}${c.term ? ` (term "${c.term}")` : ''}`)).toEqual([]);
});

it('skips only files the app never renders: no other source uses their components', () => {
  const users = UNRENDERED_SOURCES.flatMap(source => source.components.flatMap(component => sourceFiles
    .filter(file => file !== source.file && !/\/index\.ts$/u.test(file))
    .filter(file => new RegExp(`\\b${component}\\b`, 'u').test(readFileSync(file, 'utf8')))
    .map(file => `${component} in ${file}`)));
  expect(UNRENDERED_SOURCES.every(source => sourceFiles.includes(source.file))).toBe(true);
  expect(users).toEqual([]);
});
