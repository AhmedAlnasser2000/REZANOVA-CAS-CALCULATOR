// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { DEFAULT_INTEGRATION_LIMITS, validIntegrationLimits, type IntegrationDraft } from '../../lib/calculus/new-integration/types';
/** Version 2 since the switch to Rust (Integration PORT4 G1): drafts carry Rust's two limits. Version 1 drafts (with
 * TypeScript's four) are discarded, never carried forward (owner, 2026-12-09). */
export const INTEGRATION_DRAFT_KEY = 'rezanova.new-integration.drafts.v2';
const OLDER_DRAFT_KEYS = ['rezanova.new-integration.drafts.v1'];
export type FormulaView = 'compact' | 'full';
export function readFormulaView(v: unknown): FormulaView {return v && typeof v === 'object' && 'formulaView' in v && v.formulaView === 'full' ? 'full' : 'compact';}
export type SavedIntegrationDraft = {title: string; draft: IntegrationDraft; formulaView?: FormulaView};
export function readIntegrationDraft(v: unknown): IntegrationDraft {
  if (v && typeof v === 'object') {
    const a = v as Record<string, unknown>;
    if (typeof a.source === 'string' && validIntegrationLimits(a.limits)) return {source: a.source, limits: {...a.limits}};
  }
  return {source: '', limits: {...DEFAULT_INTEGRATION_LIMITS}};
}
export function loadIntegrationDrafts(storage: Pick<Storage, 'getItem'> & Partial<Pick<Storage, 'removeItem'>>): SavedIntegrationDraft[] {
  try {
    for (const key of OLDER_DRAFT_KEYS) storage.removeItem?.(key);
    const text = storage.getItem(INTEGRATION_DRAFT_KEY); if (!text || text.length > 4 * 1024 * 1024) return [];
    const raw: unknown = JSON.parse(text);
    if (!Array.isArray(raw) || raw.length > 64) return [];
    return raw.flatMap(item => item && typeof item === 'object' && typeof item.title === 'string' && item.title.length <= 120
      && item.draft && typeof item.draft.source === 'string' && validIntegrationLimits(item.draft.limits)
      ? [{title: item.title, draft: readIntegrationDraft(item.draft), formulaView: readFormulaView(item)}] : []);
  } catch {return [];}
}
export function saveIntegrationDrafts(storage: Pick<Storage, 'setItem'>, drafts: SavedIntegrationDraft[]) {
  const text = JSON.stringify(drafts);
  if (drafts.length > 64 || text.length > 4 * 1024 * 1024) throw Error('Open drafts exceed the local restore size limit. Export important derivations before closing.');
  storage.setItem(INTEGRATION_DRAFT_KEY, text);
}
