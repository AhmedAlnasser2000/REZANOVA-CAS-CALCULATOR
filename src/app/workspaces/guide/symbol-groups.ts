// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { GuideListEntry } from '../../../lib/guide/navigation';
import type { GuideSymbolGroup, GuideSymbolRow } from '../../../lib/guide/symbol-list';

/** The groups the Symbols page shows now, in order. */
export function guideSymbolGroupsOf(entries: readonly GuideListEntry[]): GuideSymbolGroup[] {
  const groups: Array<{ id: string; title: string; rows: GuideSymbolRow[] }> = [];
  for (const entry of entries) {
    if (!('symbol' in entry)) continue;
    if (groups.at(-1)?.id !== entry.group.id) groups.push({ ...entry.group, rows: [] });
    groups.at(-1)!.rows.push(entry.symbol);
  }
  return groups;
}

/** Brings a group's heading to the top of the page and gives it the focus. */
export function showSymbolGroup(id: string) {
  const heading = document.getElementById(`guide-symbols-${id}`); heading?.scrollIntoView({ block: 'start' }); heading?.focus({ preventScroll: true });
}
