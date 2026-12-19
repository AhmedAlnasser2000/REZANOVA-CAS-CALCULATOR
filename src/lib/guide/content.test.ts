// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { expect, it } from 'vitest';
import { ACTIVE_CAPABILITIES } from '../virtual-keyboard/capabilities';
import { GUIDE_ARTICLES, getGuideArticle } from './content';
import { GUIDE_DOMAINS } from './domains';
import { GUIDE_COVERAGE, MESSAGE_LINKS } from './coverage';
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
  for (const [message,path] of MESSAGE_LINKS) {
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
