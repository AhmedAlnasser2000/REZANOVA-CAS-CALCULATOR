// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// GUIDE7 control census (design 5.3): the named controls a page draws, read from the browser's accessibility tree.

import type { Locator } from '@playwright/test';
import { censusName } from '../../src/lib/guide/control-names';
import type { CensusPage, CensusRole } from '../../src/lib/guide/controls';

export type CensusControl = { page: CensusPage; role: CensusRole; name: string };

/** Accessibility roles the census reads, folded onto the roles the control list uses. */
const ROLES: Record<string, CensusRole> = {
  button: 'button', link: 'link', menuitem: 'menuitem', menuitemcheckbox: 'menuitem', menuitemradio: 'menuitem',
  tab: 'tab', checkbox: 'checkbox', radio: 'radio', switch: 'switch', textbox: 'textbox', searchbox: 'textbox',
  combobox: 'combobox', slider: 'slider', spinbutton: 'spinbutton',
};
const LINE = /^(\s*)- ([a-z]+) "((?:[^"\\]|\\.)*)"/u;

/**
 * Every named control inside `scope`, as the accessibility tree shows it (hidden elements are not in it). The subtrees
 * of `skip` (by role and name, e.g. the tab strip, which the 'tabs' state collects) are left out.
 */
export async function collectControls(scope: Locator, page: CensusPage,
  skip: readonly string[] = []): Promise<CensusControl[]> {
  const found = new Map<string, CensusControl>();
  let skipping: number | null = null;
  for (const drawnLine of (await scope.ariaSnapshot()).split('\n')) {
    // A name with a colon comes in single quotes.
    const line = drawnLine.replace(/^(\s*- )'(.*)'(:?)$/u, (_, start: string, text: string, end: string) => `${start}${text.replaceAll("''", "'")}${end}`);
    const indent = line.length - line.trimStart().length;
    if (skipping !== null && indent > skipping) continue;
    skipping = null;
    const match = LINE.exec(line);
    if (!match) continue;
    const [, , rawRole, rawName] = match;
    if (skip.includes(`${rawRole} "${rawName}"`)) { skipping = indent; continue; }
    const role = ROLES[rawRole];
    if (!role) continue;
    const name = censusName(page, role, JSON.parse(`"${rawName}"`) as string);
    if (!name) continue;
    found.set(`${role}\u0000${name}`, { page, role, name });
  }
  return [...found.values()];
}
