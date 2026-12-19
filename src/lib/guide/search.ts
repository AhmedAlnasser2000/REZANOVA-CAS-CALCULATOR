// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { CapabilityId, GuideSearchResult, GuideSymbolRef } from '../../types/calculator';
import { getActiveGuideArticles, getActiveGuideDomains } from './content';
import { copyableGuideExampleLatex, exampleRows } from './examples';
import { getActiveGuideSymbols } from './symbols';

const normalize = (text: string) => text.normalize('NFKC').toLowerCase().replaceAll('−', '-')
  .replaceAll('≤','<=').replaceAll('≥','>=').replaceAll('≠','!=').replace(/\s+/gu,' ').trim();

export function symbolMatches(symbol: GuideSymbolRef, query: string) {
  return [symbol.label, symbol.meaning, symbol.latex, symbol.keyboardPageId ?? '', symbol.id.slice(7)]
    .some(value => normalize(value).includes(normalize(query)));
}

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
      description: anchor ? section?.title ?? worked!.title : article.summary,
      route: { screen: 'article', articleId: article.id, section: anchor } });
  }
  for (const domain of getActiveGuideDomains()) {
    if (matches(domain.title) || matches(domain.summary)) results.push({
      kind:'domain', id:domain.id, title:domain.title, description:domain.summary,
      route:{screen:'domain', domainId:domain.id},
    });
  }
  for (const symbol of getActiveGuideSymbols(capabilities)) {
    if (symbolMatches(symbol, key)) results.push({
      kind:'symbol', id:symbol.id, symbolId:symbol.id, title:symbol.label, description:symbol.meaning,
      route: symbol.articleIds[0] ? { screen:'article', articleId:symbol.articleIds[0] }
        : { screen:'symbolLookup', query:symbol.label },
    });
  }
  return results.sort((a,b) => Number(matches(b.title)) - Number(matches(a.title)));
}
