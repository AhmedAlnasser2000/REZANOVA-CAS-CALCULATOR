// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { expect, it } from 'vitest';
import { ACTIVE_CAPABILITIES } from '../virtual-keyboard/capabilities';
import { GUIDE_ARTICLES, getGuideArticle } from './content';
import { GUIDE_DOMAINS } from './domains';
import { GUIDE_COVERAGE, EXPLAINED_MESSAGES } from './coverage';
import { searchGuide } from './search';
import { getActiveGuideSymbols } from './symbols';
import { APP_PAGE_WORKSPACE_KINDS } from '../../app/runtime/app-page-workspaces';
import { KEYWORDS } from '../../app/new-equation/row-kinds';

it('has a live section for every registered capability and a chapter for every open page', () => {
  expect(Object.keys(GUIDE_COVERAGE).sort()).toEqual([...APP_PAGE_WORKSPACE_KINDS].sort());
  for (const capabilities of Object.values(GUIDE_COVERAGE)) {
    expect(Object.keys(capabilities).length).toBeGreaterThan(0);
    for (const path of Object.values(capabilities)) {
      const [id, anchor] = path.split('/');
      expect(getGuideArticle(id)?.sections.some(s => s.id === anchor && s.paragraphs.length > 0), path).toBe(true);
    }
  }
  for (const keyword of KEYWORDS) expect(JSON.stringify(getGuideArticle('declarations'))).toContain(keyword);
  for (const removed of ['basics-keyboard','calculus-derivatives','trig-special-angles','linear-algebra-matrix-vector']) {
    expect(getGuideArticle(removed)).toBeUndefined();
  }
});

it('has unique, reachable articles, working symbol links and searchable titles and steps', () => {
  const ids = GUIDE_ARTICLES.map(a => a.id);
  expect(new Set(ids).size).toBe(ids.length);
  const linked = [...GUIDE_DOMAINS, ...getActiveGuideSymbols(ACTIVE_CAPABILITIES)].flatMap(item => item.articleIds);
  for (const id of linked) expect(ids).toContain(id);
  for (const article of GUIDE_ARTICLES) {
    const parts = [...article.sections, ...article.examples];
    expect(new Set(parts.map(p => p.id)).size).toBe(parts.length);
    expect(GUIDE_DOMAINS.find(d => d.id === article.domainId)?.articleIds).toContain(article.id);
    for (const id of article.relatedArticleIds) expect(ids).toContain(id);
    for (const term of [article.title,...article.examples.flatMap(e => e.steps)]) {
      expect(searchGuide(term,ACTIVE_CAPABILITIES).some(hit => hit.id === article.id), term).toBe(true);
    }
  }
});

it('routes diagnostic searches to the section that explains them', () => {
  for (const [message,path] of EXPLAINED_MESSAGES) {
    const [articleId,section] = path.split('/');
    expect(searchGuide(message, ACTIVE_CAPABILITIES).map(hit => hit.route), message)
      .toContainEqual({screen:'article',articleId,section});
  }
});

it('maps every Rust reading and diagnostic to searchable help', async () => {
  const { nodeBinder } = await import('../input-language/binder-node');
  const { inputHelp } = await import('./content/input-rules');
  const rules = (await nodeBinder()).rules;
  expect(Object.assign({}, ...inputHelp.map(g => g.rules))).toEqual(Object.fromEntries(rules.map(r => [r.id,r.title])));
  for (const {id,title} of rules) {
    const section = inputHelp.find(group => Object.hasOwn(group.rules, id))?.id;
    expect(searchGuide(title, ACTIVE_CAPABILITIES).map(hit => hit.route), id)
      .toContainEqual({screen:'article',articleId:'input-help',section});
  }
});

it('audits all open pages and exactly the disabled launcher entries', async () => {
  const { GUIDE_AUDIT, UNAVAILABLE_GUIDE_ITEMS } = await import('./coverage');
  const { DEFAULT_LAUNCHER_CATEGORIES } = await import('../../types/calculator');
  const { isLauncherEntryAvailable } = await import('../workspaces/availability');
  const disabled = DEFAULT_LAUNCHER_CATEGORIES.flatMap(c => c.entries).filter(e => !isLauncherEntryAvailable(e));
  expect(disabled.map(e => e.label).sort()).toEqual(UNAVAILABLE_GUIDE_ITEMS.map(e => e.controls).sort());
  expect(Object.keys(GUIDE_AUDIT).sort()).toEqual([...APP_PAGE_WORKSPACE_KINDS].sort());
  const examples = GUIDE_ARTICLES.flatMap(a => a.examples.map(e => e.id));
  expect(new Set(examples).size).toEqual(examples.length);
  const referenced = new Set<string>();
  for (const item of [...Object.values(GUIDE_AUDIT).flat(), ...UNAVAILABLE_GUIDE_ITEMS]) {
    expect(item.evidence).toBeTruthy();
    if (item.status === 'partial' || item.status === 'missing') expect(item.gap).toBeTruthy();
    if (item.status === 'missing') continue;
    for (const path of [item.instructions, item.recovery]) {
      const [id,anchor] = path.split('/');
      expect(getGuideArticle(id)?.sections.some(s => s.id === anchor), path).toBe(true);
    }
    for (const id of item.examples) {
      expect(examples, item.controls).toContain(id);
      referenced.add(id);
    }
  }
  expect([...referenced].sort()).toEqual(examples.sort());
  const welcome = getGuideArticle('welcome')!.sections.find(s => s.id === 'availability')!;
  for (const entry of disabled) expect(welcome.paragraphs.join(' ')).toContain(entry.label);
});

it('checks the Equation key catalog and Notebook authoring registries against the manual', async () => {
  const { LOGIC_SYMBOLS, EQUATION_PHONE_EXTRAS } = await import('../../app/new-equation/symbols');
  const { NOTEBOOK_STARTER_TEMPLATES } = await import('../notebook/document/templates');
  const { NOTEBOOK_SEMANTIC_KINDS } = await import('../notebook/document/structured-blocks');
  const symbols = getActiveGuideSymbols(ACTIVE_CAPABILITIES);
  for (const key of LOGIC_SYMBOLS) {
    expect(symbols.find(s => s.label === key.label && key.commands.includes(s.latex))?.articleIds).toContain('logic-rows');
  }
  const phone = getGuideArticle('keyboard')!.sections.find(s => s.id === 'phone-functions')!.paragraphs.join(' ');
  const extras = {'inverse-trig':'inverse', hyperbolic:'hyperbolic', 'reciprocal-trig':'reciprocal', exp:'exp',
    dot:'multiplication dot', imaginary:'imaginary unit', degree:'degree sign'};
  expect(Object.keys(extras).sort()).toEqual([...EQUATION_PHONE_EXTRAS].sort());
  for (const word of Object.values(extras)) expect(phone).toContain(word);
  const writing = getGuideArticle('write')!.sections.flatMap(s => s.paragraphs).join(' ');
  for (const {label} of NOTEBOOK_STARTER_TEMPLATES) expect(writing).toContain(label);
  for (const kind of NOTEBOOK_SEMANTIC_KINDS) expect(writing).toContain(kind);
});

it('names every 3D control set, action and setting as the app does', async () => {
  const { VIEW_ACTIONS, VIEW_SETS, viewInputName } = await import('../graphing/three-controls/bindings');
  const { sections } = getGuideArticle('graph-3d-controls')!;
  const words = (id: string) => sections.find(s => s.id === id)!.paragraphs.join(' ');
  for (const set of VIEW_SETS) {
    const about = sections.find(s => s.id === 'sets')!.paragraphs.filter(p => p.startsWith(`${set.name} turns`));
    expect(about, set.name).toHaveLength(1);
    // Its paragraph names what turns, moves and zooms, in the settings' own words, and nothing that belongs to another set.
    const own = [...set.bindings.turn, ...set.bindings.move, ...set.bindings.zoom, ...set.bindings.look].map(input => viewInputName(input));
    const all = [...new Set(VIEW_SETS.flatMap(({ bindings: b }) => [...b.turn, ...b.move, ...b.zoom, ...b.look]))].map(input => viewInputName(input))
      .sort((a, b) => b.length - a.length);
    const found = new Set<string>();
    let rest = about[0]!;
    for (const name of all) if (rest.includes(name)) { found.add(name); rest = rest.replaceAll(name, ''); }
    expect([...found].sort(), set.name).toEqual([...own].sort());
  }
  const text = sections.flatMap(s => s.paragraphs).join(' ').toLowerCase();
  const inOtherWords: Partial<Record<string, string>> = { pick: 'read a point', centre: 'brings a point to the middle', home: 'back to the first view',
    lens: 'turns perspective on or off', walk: 'turns walk on or off', walkForward: 'goes forward', walkBack: 'goes back', walkLeft: 'goes left',
    walkRight: 'goes right', walkUp: 'lets you rise', walkDown: 'lets you sink' };
  expect(VIEW_ACTIONS.map(({ id, name }) => inOtherWords[id] ?? name.toLowerCase()).filter(words => !text.includes(words))).toEqual([]);
  // The keys every set shares, beside what they do.
  for (const [id, said] of [['walkForward', 'W goes forward'], ['walkBack', 'S goes back'], ['walkLeft', 'A goes left'], ['walkRight', 'D goes right'],
    ['walkUp', 'E lets you rise'], ['walkDown', 'Q lets you sink']] as const) {
    expect(words('walk'), id).toContain(said);
    for (const set of VIEW_SETS) expect(set.bindings[id].map(input => viewInputName(input)), id).toEqual([said[0]]);
  }
  for (const [id, key] of [['lens', 'P'], ['centre', 'F'], ['walk', 'G']] as const) {
    expect(words('keys')).toContain(`${key} ${id === 'centre' ? 'brings' : 'turns'}`);
    for (const set of VIEW_SETS) expect(set.bindings[id].map(input => viewInputName(input)), id).toContain(key);
  }
});

it('finds the exact expandable section from its title, mathematical source and explanation', () => {
  for (const article of GUIDE_ARTICLES) for (const part of article.sections.filter(s => s.depth)) {
    for (const term of [part.title, ...part.paragraphs, ...(part.formula ? [part.formula] : [])]) {
      const found = searchGuide(term, ACTIVE_CAPABILITIES).find(r => r.kind === 'article' && r.id === article.id);
      expect(found?.route, term).toEqual({screen:'article',articleId:article.id,section:part.id});
    }
  }
});

it('keeps the wording the GUIDE7 outside review corrected', () => {
  const article = (id: string) => GUIDE_ARTICLES.find(a => a.id === id)!;
  const text = (id: string, sectionId: string) => article(id).sections.find(s => s.id === sectionId)!.paragraphs.join(' ');
  expect(text('complex', 'color')).not.toContain('Each input point has a complex output');
  expect(text('complex', 'color')).toContain('Those two points are poles');
  expect(text('graph', 'investigation')).toContain(article('parameters').title);
  expect(text('graph', 'investigation')).toContain(article('logic-rows').examples.find(e => e.id === 'positive')!.title);
  expect(text('complex', 'counts').toLowerCase()).toContain('a cut may still be present');
  const rational = article('primitive').examples.find(e => e.id === 'rational')!;
  expect(rational.expected).toContain('a = i/2 and a = −i/2');
  expect(rational.expected).toContain('x + i and x − i');
});

