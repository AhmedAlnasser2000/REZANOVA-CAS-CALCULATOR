// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { GuideRoute } from '../../types/calculator';
import { getGuideArticle } from './content';

export interface ReadingPosition { articleId: string; section?: string; offset: number; expanded?: string[] }
interface ReadingData { bookmarks: string[]; last?: ReadingPosition }
const READING_KEY = 'rezanova.guide.reading.v1';

export function readGuideData(): ReadingData {
  try {
    const value = JSON.parse(localStorage.getItem(READING_KEY) ?? 'null');
    const valid = (id: unknown): id is string => typeof id === 'string' && Boolean(getGuideArticle(id));
    const bookmarks = Array.isArray(value?.bookmarks) ? Array.from(new Set<string>(value.bookmarks.filter(valid))) : [];
    const last = value?.last;
    if (!valid(last?.articleId)) return { bookmarks };
    const article = getGuideArticle(last.articleId)!;
    const section = [...article.sections, ...article.examples].find(s => s.id === last.section)?.id;
    const expanded = Array.isArray(last.expanded)
      ? article.sections.filter(s => (s.depth || s.messages) && last.expanded.includes(s.id)).map(s => s.id)
      : undefined;
    return { bookmarks, last: { articleId: last.articleId, section, expanded,
      offset: Number.isFinite(last.offset) && last.offset >= 0 && section === last.section ? last.offset : 0 } };
  } catch {
    return { bookmarks: [] };
  }
}

export function saveGuideData(data: ReadingData) {
  try {
    if (data.bookmarks.length || data.last) localStorage.setItem(READING_KEY, JSON.stringify(data));
    else localStorage.removeItem(READING_KEY);
    return true;
  } catch { return false; }
}

export type ReadingVisit = { route: GuideRoute; scroll?: number; expanded?: string[]; /** Opened from an article, which Back returns to. */ fromArticle?: boolean };
