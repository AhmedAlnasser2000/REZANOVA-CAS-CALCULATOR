// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { GraphPaneViewStateV1, GraphSpaceV1 } from './contracts/types';

// The spaces a 3D graph stands in (APP-FRAME1 F3b), without Three, so that the interface can read them too. Their
// colours are theme tokens (`--paint-graph-space-…`), which the page hands to the renderer.

export type GraphSpaceMeasures = {
  /** How strong a fine and a coarse line of the ground is. */
  readonly minor: number; readonly major: number;
  /** The strength of the light from all around and from the sun. */
  readonly around: number; readonly sunlight: number;
};
export const GRAPH_SPACES: Readonly<Record<GraphSpaceV1, GraphSpaceMeasures>> = {
  studio: { minor: 0.13, major: 0.26, around: 1.35, sunlight: 1.7 },
  day: { minor: 0.16, major: 0.34, around: 1.7, sunlight: 2 },
  evening: { minor: 0.13, major: 0.28, around: 1.25, sunlight: 1.8 },
  dark: { minor: 0.2, major: 0.42, around: 1.2, sunlight: 1.6 },
};

/**
 * How far the horizon's colour reaches into the sky and into the ground: the sine of the angle at which a third of it is
 * left. The ground stays solid up to the horizon, and the sky only grows a little lighter (owner, 2026-12-27: no strip, no fog).
 */
export const GRAPH_HORIZON = { plain: { sky: 0.09, ground: 0.004 }, line: { sky: 0.035, ground: 0.006 } } as const;

export const GRAPH_SPACE_NAMES: ReadonlyArray<{ readonly value: GraphSpaceV1; readonly label: string }> = [
  { value: 'studio', label: 'Studio' }, { value: 'day', label: 'Day' }, { value: 'evening', label: 'Evening' }, { value: 'dark', label: 'Dark' },
];
export const FIRST_GRAPH_SPACE: GraphSpaceV1 = 'studio';

/** The space a person chose last; whatever is missing or damaged is the first one. */
export function sanitizeGraphSpace(value: unknown): GraphSpaceV1 {
  return GRAPH_SPACE_NAMES.find((space) => space.value === value)?.value ?? FIRST_GRAPH_SPACE;
}

/** A graph saved before there were spaces: one that stood in 3D keeps the dark it had, another has not been seen in 3D yet. */
export function graphSpaceOfSaved(space: GraphSpaceV1 | null | undefined, pane: Pick<GraphPaneViewStateV1, 'dimension'>): GraphSpaceV1 | null {
  return space !== undefined ? space : pane.dimension === '3d' ? 'dark' : null;
}
