// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type {
  CapabilityId,
  GuideHomeEntry,
  GuideRoute,
  GuideRouteMeta,
  GuideSearchResult,
} from '../../types/calculator';
import {
  getActiveGuideArticles,
  getActiveGuideDomains,
  getActiveGuideHomeEntries,
  getGuideArticle,
  getGuideArticlesForDomain,
} from './content';
import { getActiveGuideSymbols } from './symbols';
import { searchGuide } from './search';

export type GuideListEntry =
  | {
      id: string;
      hotkey?: string;
      title: string;
      description: string;
      route: GuideRoute;
    }
  | {
      id: string;
      hotkey?: string;
      title: string;
      description: string;
      route: GuideRoute;
      resultKind: GuideSearchResult['kind'];
    };

/** A symbol opens its article; a symbol without one keeps the lookup where it is. */
export function symbolRoute(articleIds: readonly string[], query: string): GuideRoute {
  return articleIds[0] ? { screen: 'article', articleId: articleIds[0] } : { screen: 'symbolLookup', query };
}

export function getGuideRouteMeta(
  route: GuideRoute,
  enabledCapabilities: readonly CapabilityId[],
): GuideRouteMeta {
  switch (route.screen) {
    case 'home':
      return {
        title: 'Guide Home',
        breadcrumb: ['Guide', 'Home'],
        description: 'Browse active topics and the symbol reference.',
        focusTarget: 'menu',
      };
    case 'domain': {
      const domain = getActiveGuideDomains(enabledCapabilities).find((item) => item.id === route.domainId);
      return {
        title: domain?.title ?? 'Domain',
        breadcrumb: ['Guide', domain?.title ?? 'Domain'],
        description: domain?.summary ?? 'Browse articles for this domain.',
        focusTarget: 'menu',
      };
    }
    case 'article': {
      const article = getGuideArticle(route.articleId);
      const domain = article ? getActiveGuideDomains(enabledCapabilities).find((item) => item.id === article.domainId) : undefined;
      return {
        title: article?.title ?? 'Article',
        breadcrumb: ['Guide', domain?.title ?? 'Article', article?.title ?? 'Article'],
        description: article?.summary ?? 'Read this guide article.',
        focusTarget: 'article',
      };
    }
    case 'symbolLookup':
      return {
        title: 'Symbol Lookup',
        breadcrumb: ['Guide', 'Symbol Lookup'],
        description: 'Search active symbols, operators, keyboard pages, and support levels.',
        focusTarget: 'search',
      };
    case 'search':
      return {
        title: 'Search',
        breadcrumb: ['Guide', 'Search'],
        description: route.query.trim()
          ? `Search results for "${route.query.trim()}".`
          : 'Search domains, articles and symbols.',
        focusTarget: 'search',
      };
  }
}

export function getGuideParentRoute(route: GuideRoute): GuideRoute | null {
  switch (route.screen) {
    case 'home':
      return null;
    case 'domain':
    case 'symbolLookup':
    case 'search':
      return { screen: 'home' };
    case 'article': {
      const article = getGuideArticle(route.articleId);
      return article ? { screen: 'domain', domainId: article.domainId } : { screen: 'home' };
    }
  }
}

export function clampGuideIndex(index: number, count: number) {
  if (count <= 0) {
    return 0;
  }

  return Math.min(Math.max(index, 0), count - 1);
}

export function moveGuideIndex(index: number, delta: number, count: number) {
  return clampGuideIndex(index + delta, count);
}

function homeEntryToRoute(entry: GuideHomeEntry): GuideRoute {
  if (entry.id === 'symbolLookup') {
    return { screen: 'symbolLookup', query: '' };
  }

  return { screen: 'domain', domainId: entry.id };
}

export function getGuideListEntries(
  route: GuideRoute,
  enabledCapabilities: readonly CapabilityId[],
): GuideListEntry[] {
  switch (route.screen) {
    case 'home':
      return getActiveGuideHomeEntries(enabledCapabilities).map((entry) => ({
        id: entry.id,
        hotkey: entry.hotkey,
        title: entry.title,
        description: entry.description,
        route: homeEntryToRoute(entry),
      }));
    case 'domain':
      return getGuideArticlesForDomain(route.domainId)
        .filter((article) => getActiveGuideArticles(enabledCapabilities).some((candidate) => candidate.id === article.id))
        .map((article, index) => ({
          id: article.id,
          hotkey: `${index + 1}`,
          title: article.title,
          description: article.summary,
          route: { screen: 'article', articleId: article.id } as GuideRoute,
        }));
    case 'symbolLookup':
      return getActiveGuideSymbols(enabledCapabilities)
        .filter((symbol) => {
          const query = route.query.trim().toLowerCase();
          if (!query) {
            return true;
          }

          return symbol.label.toLowerCase().includes(query)
            || symbol.meaning.toLowerCase().includes(query)
            || (symbol.keyboardPageId ?? '').toLowerCase().includes(query);
        })
        .map((symbol) => ({
          id: symbol.id,
          title: symbol.label,
          description: `${symbol.meaning} • ${symbol.keyboardPageId ?? 'no page'}`,
          route: symbolRoute(symbol.articleIds, route.query),
          resultKind: 'symbol' as const,
        }));
    case 'search':
      return searchGuide(route.query, enabledCapabilities).map((result) => ({
        id: `${result.kind}-${result.id}`,
        title: result.title,
        description: result.description,
        route: result.route,
        resultKind: result.kind,
      }));
    case 'article':
      return [];
  }
}
