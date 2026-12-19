// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { useCallback, useEffect, useRef, useState } from 'react';
import { readGuideData, saveGuideData, type ReadingPosition, type ReadingVisit } from '../../lib/guide/reading';
import { getSelectedGuideExample } from '../../lib/guide/examples';
import { getGuideArticle } from '../../lib/guide/content';
import {
  clampGuideIndex,
  getGuideListEntries,
  getGuideRouteMeta,
} from '../../lib/guide/navigation';
import type {
  CapabilityId,
  GuideRoute,
} from '../../types/calculator';

type GuideSelectionState = {
  home: number;
  domain: Record<string, number>;
  symbolLookup: number;
  search: number;
  article: Record<string, number>;
};

type UseGuideRuntimeOptions = {
  enabledCapabilities: readonly CapabilityId[];
};

function defaultGuideSelection(): GuideSelectionState {
  return {
    home: 0,
    domain: {},
    symbolLookup: 0,
    search: 0,
    article: {},
  };
}

/** The Guide page's route and per-route selection. */
export function useGuideRuntime({ enabledCapabilities }: UseGuideRuntimeOptions) {
  const [initial] = useState(readGuideData);
  const saved = useRef({ ...initial });
  const [bookmarks, setBookmarks] = useState(initial.bookmarks);
  const [sessionOnly, setSessionOnly] = useState(false);
  const [visit, setVisit] = useState<ReadingVisit>(() => initial.last
    ? { route: { screen: 'article', articleId: initial.last.articleId, section: initial.last.section }, scroll: initial.last.offset }
    : { route: { screen: 'home' } });
  const guideRoute = visit.route;
  const expanded = useRef(initial.last?.expanded);
  const stack = useRef<ReadingVisit[]>([]);
  const scroll = useRef<number | undefined>(initial.last?.section ? undefined : visit.scroll);
  const pending = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  const flush = useCallback(() => {
    clearTimeout(pending.current);
    pending.current = undefined;
    setSessionOnly(!saveGuideData(saved.current));
  }, [saved]);
  useEffect(() => {
    function savePending() {
      if (pending.current !== undefined) flush();
    }
    window.addEventListener('pagehide', savePending);
    return () => {
      window.removeEventListener('pagehide', savePending);
      savePending();
    };
  }, [flush]);
  const record = useCallback((top: number, last?: ReadingPosition) => {
    scroll.current = top;
    if (!last) return;
    expanded.current = last.expanded;
    saved.current.last = last;
    clearTimeout(pending.current);
    pending.current = setTimeout(flush, 200);
  }, [flush, saved]);
  const toggleBookmark = (id: string) => {
    saved.current.bookmarks = bookmarks.includes(id) ? bookmarks.filter(item => item !== id) : [...bookmarks, id];
    setBookmarks(saved.current.bookmarks);
    flush();
  };
  const reset = () => {
    saved.current.bookmarks = [];
    saved.current.last = undefined;
    setBookmarks([]);
    expanded.current = undefined;
    stack.current = [];
    scroll.current = 0;
    setVisit({ route: { screen: 'home' } });
    flush();
  };
  const [guideSelection, setGuideSelection] =
    useState<GuideSelectionState>(() => defaultGuideSelection());

  const guideRouteMeta = getGuideRouteMeta(guideRoute);
  const guideListEntries = getGuideListEntries(guideRoute, enabledCapabilities);
  const currentGuideSelectionIndex =
    guideRoute.screen === 'home'
      ? guideSelection.home
      : guideRoute.screen === 'domain'
        ? guideSelection.domain[guideRoute.domainId] ?? 0
        : guideRoute.screen === 'symbolLookup'
          ? guideSelection.symbolLookup
          : guideRoute.screen === 'search'
              ? guideSelection.search
              : guideRoute.screen === 'article'
                ? (guideSelection.article[guideRoute.articleId] ?? 0)
                : 0;
  const selectedGuideListEntry = guideListEntries.length > 0
    ? guideListEntries[clampGuideIndex(currentGuideSelectionIndex, guideListEntries.length)]
    : undefined;
  const guideArticle =
    guideRoute.screen === 'article'
      ? getGuideArticle(guideRoute.articleId)
      : null;
  const selectedGuideExample =
    guideRoute.screen === 'article'
      ? getSelectedGuideExample(guideArticle ?? undefined, currentGuideSelectionIndex)
      : undefined;
  const guideSearchQuery =
    guideRoute.screen === 'search' || guideRoute.screen === 'symbolLookup'
      ? guideRoute.query
      : '';

  function openGuideRoute(route: GuideRoute) {
    stack.current.push({ route: guideRoute, scroll: scroll.current, expanded: expanded.current });
    expanded.current = undefined;
    if (stack.current.length > 100) stack.current.shift();
    scroll.current = undefined;
    setVisit({ route });
  }

  function back() {
    const previous: ReadingVisit = stack.current.pop() ?? { route: { screen: 'home' } as const };
    expanded.current = previous.expanded;
    scroll.current = previous.scroll;
    setVisit(previous);
  }

  function setCurrentGuideSelectionIndex(index: number) {
    setGuideSelection((currentSelection) => {
      if (guideRoute.screen === 'home') {
        return { ...currentSelection, home: index };
      }

      if (guideRoute.screen === 'domain') {
        return {
          ...currentSelection,
          domain: {
            ...currentSelection.domain,
            [guideRoute.domainId]: index,
          },
        };
      }

      if (guideRoute.screen === 'symbolLookup') {
        return { ...currentSelection, symbolLookup: index };
      }

      if (guideRoute.screen === 'search') {
        return { ...currentSelection, search: index };
      }

      if (guideRoute.screen === 'article') {
        return {
          ...currentSelection,
          article: {
            ...currentSelection.article,
            [guideRoute.articleId]: index,
          },
        };
      }

      return currentSelection;
    });
  }

  function setGuideQuery(query: string) {
    if (guideRoute.screen === 'search' || guideRoute.screen === 'symbolLookup') {
      scroll.current = 0;
      setVisit({ route: { screen: guideRoute.screen, query } });
    }
  }

  return {
    reader: { visit, scroll, expanded, back, bookmarks, toggleBookmark, reset, record, sessionOnly },
    currentGuideSelectionIndex,
    guideArticle,
    guideListEntries,
    guideRoute,
    guideRouteMeta,
    guideSearchQuery,
    guideSelection,
    openGuideRoute,
    selectedGuideExample,
    selectedGuideListEntry,
    setCurrentGuideSelectionIndex,
    setGuideQuery,
  };
}
