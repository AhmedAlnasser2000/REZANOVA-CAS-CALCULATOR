// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { expect, it } from 'vitest';
import { ACTIVE_CAPABILITIES } from '../virtual-keyboard/capabilities';
import { GUIDE_ARTICLES } from './content';
import { getActiveGuideSymbols } from './symbols';
import { guideSymbolGroups, REBUILT_SYMBOLS } from './symbol-list';

const groups = guideSymbolGroups(ACTIVE_CAPABILITIES); const rows = groups.flatMap((group) => group.rows);
const found = (query: string) => guideSymbolGroups(ACTIVE_CAPABILITIES, query).flatMap((group) => group.rows.map((row) => row.meaning));

it('has a row for every symbol a keyboard can insert, and each one once', () => {
  const labels = rows.flatMap((row) => row.keys); const missing = getActiveGuideSymbols(ACTIVE_CAPABILITIES).map((symbol) => symbol.label).filter((label) => !labels.includes(label));
  expect(missing).toEqual([]); expect(new Set(rows.map((row) => row.id)).size).toBe(rows.length);
  for (const { route } of rows) expect(route.screen === 'article' && GUIDE_ARTICLES.some((article) => article.id === route.articleId)).toBe(true);
});

it('puts the symbols of the workspaces being rebuilt last', () => { expect(groups.at(-1)!.id).toBe(REBUILT_SYMBOLS); expect(groups.at(-1)!.rows).toHaveLength(39); expect(groups.slice(0, -1).every((group) => group.rows.every((row) => row.latex))).toBe(true); });

it('finds a word where a word starts, a sign anywhere, and both spellings of a sign', () => {
  expect(found('int')).toContain('Integral'); expect(found('int').filter((meaning) => /point/iu.test(meaning) && !/integral|\bint/iu.test(meaning))).toEqual([]);
  expect(found('<=')).toEqual(found('≤')); expect(found('<=').length).toBeGreaterThan(0); expect(found('combinations')).toEqual(['Choices where order does not matter']); expect(found('no such sign')).toEqual([]);
});
