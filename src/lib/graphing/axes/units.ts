// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/** Plain numbers, or multiples of π. */
export type AxisUnit = 'plain' | 'pi';
/** What the numbers of each axis count in. It is the person's own choice for all graphs, and never changes a curve. */
export type AxisUnits = { readonly x: AxisUnit; readonly y: AxisUnit };

export const PLAIN_AXES: AxisUnits = { x: 'plain', y: 'plain' };

/** A stored choice; whatever is missing or damaged is plain. */
export function sanitizeAxisUnits(value: unknown): AxisUnits {
  const stored = value && typeof value === 'object' ? value as Partial<Record<'x' | 'y', unknown>> : {};
  return { x: stored.x === 'pi' ? 'pi' : 'plain', y: stored.y === 'pi' ? 'pi' : 'plain' };
}
