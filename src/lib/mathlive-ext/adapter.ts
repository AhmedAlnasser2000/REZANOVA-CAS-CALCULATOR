// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Ahmed Faisal Alnasser
//
// The package's only access to MathLive internals (math input language spec §10: internals sit in one adapter file
// with tests; MathLive is pinned exactly at 0.111.4). Checked by `prototypes/mathlive/tests/overlay.spec.ts` ("marks
// follow a field that moves"), which fails if MathLive renames what this reads.
//
// Stale boxes (found in W0A-8, 2026-12-03): `getElementInfo(offset).bounds` comes from a per-field cache that
// MathLive fills on first use and clears only when it renders. A field that moves without being rendered again (a
// row above grows, the layout reflows to one column) keeps answering with its old screen boxes, so the marks drew
// where the symbols used to be. Clearing the cache before the overlay reads the boxes makes them live.
import type { MathfieldElement } from 'mathlive';

interface WithInternals { _mathfield?: { atomBoundsCache?: Map<string, unknown> } }

/** Drops MathLive's cached atom boxes, so the next `getElementInfo` measures the field where it is now. */
export function forgetCachedBounds(field: MathfieldElement): void {
  (field as unknown as WithInternals)._mathfield?.atomBoundsCache?.clear();
}
