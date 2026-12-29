// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { readFileSync } from 'node:fs';
import { expect, it } from 'vitest';
import { DEFAULT_SETTINGS } from '../../types/calculator';
import { settingsSchema } from './schemas';

/** The names in a struct of the desktop app's state file, as they are written there. */
function fieldsOf(struct: string): string[] {
  const source = readFileSync('src-tauri/src/lib.rs', 'utf8');
  const start = source.indexOf(`struct ${struct} {`);
  const body = source.slice(start, source.indexOf('\n}', start));
  return [...body.matchAll(/^ {4}(\w+):/gmu)].map(([, name]) => name.replace(/_([a-z0-9])/gu, (_, letter: string) => letter.toUpperCase())).sort();
}

it('the desktop app stores every setting there is, and takes a change of each', () => {
  const settings = Object.keys(DEFAULT_SETTINGS).sort();
  expect(fieldsOf('Settings')).toEqual(settings);
  expect(fieldsOf('SettingsPatch')).toEqual(settings);
});

it('what the desktop app writes for a setting nobody changed reads as its default', () => {
  // The desktop app holds `{}` for the settings that only the web side understands.
  const read = settingsSchema.parse({ outputStyle: 'both', historyEnabled: true, notebook: {}, graphAxes: {}, graph3dControls: {} });
  expect(read.notebook).toEqual(DEFAULT_SETTINGS.notebook);
});
