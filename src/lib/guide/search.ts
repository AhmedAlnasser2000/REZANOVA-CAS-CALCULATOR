// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { CapabilityId, GuideSearchResult } from '../../types/calculator';
import { getActiveGuideArticles, getActiveGuideDomains } from './content';
import { copyableGuideExampleLatex, exampleRows } from './examples';
import { guideSymbolGroups } from './symbol-list';

const normalize = (text: string) => text.normalize('NFKC').toLowerCase().replaceAll('−', '-')
  .replaceAll('≤','<=').replaceAll('≥','>=').replaceAll('≠','!=').replace(/\s+/gu,' ').trim();

export function searchGuide(query: string, capabilities: readonly CapabilityId[]): GuideSearchResult[] {
  const key = normalize(query);
  if (!key) return [];
  const matches = (s: string) => normalize(s).includes(key);
  const results: GuideSearchResult[] = [];
  for (const article of getActiveGuideArticles()) {
    const section = article.sections.find(s => matches(s.title) || s.messages?.some(matches) || s.keywords?.some(matches))
      ?? article.sections.find(s => s.paragraphs.some(matches) || (s.formula && matches(s.formula)));
    const worked = article.examples.find(e =>
      [e.title, e.explanation, e.expected, ...e.steps, copyableGuideExampleLatex(e), ...exampleRows(e)].some(matches));
    const title = matches(article.title);
    if (!title && !matches(article.summary) && !section && !worked) continue;
    const anchor = title ? undefined : section?.id ?? worked?.id;
    results.push({ kind: 'article', id: article.id, title: article.title,
      description: anchor ? `In the part “${section?.title ?? worked!.title}”` : article.summary, domainId: article.domainId,
      route: { screen: 'article', articleId: article.id, section: anchor } });
  }
  for (const domain of getActiveGuideDomains()) {
    if (matches(domain.title) || matches(domain.summary)) results.push({
      kind:'domain', id:domain.id, title:domain.title, description:domain.summary,
      route:{screen:'domain', domainId:domain.id},
    });
  }
  for (const row of guideSymbolGroups(capabilities, query).flatMap((group) => group.rows)) {
    results.push({ kind: 'symbol', id: row.id, symbolId: row.id, title: row.keys.join(' '), description: row.meaning, route: row.route });
  }
  return results.sort((a,b) => Number(matches(b.title)) - Number(matches(a.title)));
}
