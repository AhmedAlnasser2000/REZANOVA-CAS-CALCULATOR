// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// GUIDE7 control census (design 5.3): how a drawn control's accessible name becomes the name the census and the
// source scan compare with the Guide's control list. Pure functions, shared by the browser census and unit tests.

import { GUIDE_ARTICLES } from './content';
import type { CensusPage, CensusRole } from './controls';
import { GUIDE_DOMAINS } from './domains';
import { guideSymbolGroups } from './symbol-list';
import { ACTIVE_CAPABILITIES } from '../virtual-keyboard/capabilities';

/**
 * A control's name as the census compares it: spacing collapsed, the state the app appends after a colon dropped
 * ("Line and paragraph spacing: Default"), and every number replaced by # so a count or a tab number is one name.
 */
export function normaliseControlName(name: string): string {
  return name.replace(/\s+/gu, ' ').trim().replace(/: .*$/u, '').replace(/\d+(?:[.,]\d+)*/gu, '#');
}

/** Every title the Guide shows as an entry of its own: articles, their sections and examples, and the chapters. */
const GUIDE_ENTRIES = new Set([
  ...GUIDE_ARTICLES.flatMap(article => [article.title, ...article.sections.map(s => s.title), ...article.examples.map(e => e.title)]),
  ...GUIDE_DOMAINS.map(domain => domain.title),
].map(normaliseControlName));
/** An entry's button also names what the entry says under its title and where it belongs. */
const ENTRY_TITLES = [...GUIDE_ARTICLES, ...GUIDE_DOMAINS].map((entry) => `${normaliseControlName(entry.title)} `);
const SYMBOL_GROUPS = guideSymbolGroups(ACTIVE_CAPABILITIES);
const SYMBOL_GROUP_TITLES = new Set(SYMBOL_GROUPS.map((group) => group.title));
/** A symbol's row reads its sign, its meaning, what to type and where its key is. */
const SYMBOL_MEANINGS = SYMBOL_GROUPS.flatMap((group) => group.rows.map((row) => ` ${normaliseControlName(row.meaning)} `));

/**
 * Names the census leaves out because a person or the Guide's own text wrote them, not the app's controls: a stored
 * History group or notebook revision (named by its title and date), and the Guide's articles and symbols listed as entries.
 */
export function isUserContent(page: CensusPage, role: CensusRole, name: string): boolean {
  if (page === 'history' && role === 'button' && /^[A-Z][a-z]{2} #, # # items?$/u.test(name)) return true; // a date group
  if (page === 'notebook' && / · /u.test(name)) return true; // a stored notebook or revision, with its date or size
  if (page === 'guide' && role === 'button' && (GUIDE_ENTRIES.has(name) || SYMBOL_GROUP_TITLES.has(name)
    || ENTRY_TITLES.some((title) => name.startsWith(title)) || SYMBOL_MEANINGS.some((meaning) => name.includes(meaning)))) return true;
  return false;
}

/**
 * The name the census records for a drawn control, or null when it is content rather than a control. A control
 * named after what a person typed keeps one entry: the typed part becomes a placeholder.
 */
export function censusName(page: CensusPage, role: CensusRole, rawName: string): string | null {
  const name = normaliseControlName(rawName);
  if (!name || isUserContent(page, role, name)) return null;
  if (page === 'tabs' && role === 'tab') return '<tab>'; // a tab is named by its document's title
  if (page === 'tabs' && role === 'button') { // a menu's Close and Close others keep their names
    const tabAction = /^(Open actions for|Close) (?!Notebook )(.+)$/u.exec(name);
    if (tabAction) return `${tabAction[1]} <tab>`;
    if (name.endsWith('. Show the open tabs')) return '<tab>. Show the open tabs'; // a phone's title bar
  }
  if (page === 'tabs' && role === 'menuitem') { // a phone's list of open tabs
    const tabAction = /^(Close|Rename) (?!others$)(.+)$/u.exec(name);
    if (tabAction) return `${tabAction[1]} <tab>`;
    if (name.endsWith(' #')) return '<tab>';
  }
  if (page === 'graphing' || page === 'guide') { // the Guide's live example shows Graph rows (GUIDE8)
    const parameter = /^(.+) (slider|value|min|max|step|play options)$/u.exec(name);
    if (parameter && !/ /u.test(parameter[1])) return `<parameter> ${parameter[2]}`;
    if (/^Play [^ ]+$/u.test(name)) return 'Play <parameter>';
    if (/^(Graph number domain|Expression list), /u.test(name)) return name.slice(0, name.indexOf(',')); // says its state after it
    if (name.startsWith('Point (')) return 'Point <coordinates>'; // the label of a point read on a surface
  }
  if (page === 'equation' && name.startsWith('Stop solving for ')) return 'Stop solving for <name>';
  if (page === 'equation' && name.startsWith('Go to ')) return 'Go to <polynomial>'; // p₁ in a row of the answer
  if (page === 'settings' && role === 'button') {
    if (name.startsWith('Add to ')) return 'Add to <action>'; // one pair per action of the 3D controls
    if (/^Remove .+ from .+$/u.test(name)) return 'Remove <input> from <action>';
  }
  return name;
}
