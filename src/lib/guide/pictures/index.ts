// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { GuidePictureData, GuidePictureNode } from './types';

/** The 2D graph examples that show a drawn picture of their result (GUIDE8). */
export const GUIDE_PICTURE_IDS = ['points', 'parabola', 'jump', 'region', 'circle', 'rose', 'path', 'integrand-view', 'poles'] as const;
export type GuidePictureId = (typeof GUIDE_PICTURE_IDS)[number];

/** What each picture shows, for readers who cannot see it. */
export const GUIDE_PICTURE_ALT: Readonly<Record<GuidePictureId, string>> = {
  points: 'Three points at (−1, 1), (0, 0) and (1, 1), with no curve between them.',
  parabola: 'The parabola y = x² + 2x + 1, at a = 2, touching the x-axis once, at x = −1.',
  jump: 'A piecewise graph: x² up to x = 1, then 3 − x, with an open circle at (1, 1) and a filled point at (1, 2).',
  region: 'The region from y = x² up to y = 4, shaded: the parabola is solid and the line y = 4 is dashed because it is left out.',
  circle: 'The circle x² + y² = 9, of radius 3 around the origin.',
  rose: 'A four-petal rose, r = 2 cos 2θ, its petals meeting at the origin.',
  path: 'The path (sin 3t, cos 2t): a loop through (0, 1) whose arms cross at (0, −0.5) and turn back at (−1, −1) and (1, −1).',
  'integrand-view': 'The bell-shaped curve y = 1/(x² + 1), highest at (0, 1) and always above the x-axis.',
  poles: 'y = tan x, with a dashed vertical asymptote wherever cos x = 0 (x = ±π/2, ±3π/2, ±5π/2) and one branch between each pair.',
};

// One dynamic import per picture: none is in the startup bundle, and an article loads only its own.
const LOADERS: Readonly<Record<GuidePictureId, () => Promise<{ default: unknown }>>> = {
  points: () => import('./points.picture.json'),
  parabola: () => import('./parabola.picture.json'),
  jump: () => import('./jump.picture.json'),
  region: () => import('./region.picture.json'),
  circle: () => import('./circle.picture.json'),
  rose: () => import('./rose.picture.json'),
  path: () => import('./path.picture.json'),
  'integrand-view': () => import('./integrand-view.picture.json'),
  poles: () => import('./poles.picture.json'),
};

export function isGuidePictureId(id: string): id is GuidePictureId {
  return (GUIDE_PICTURE_IDS as readonly string[]).includes(id);
}

const isRecord = (value: unknown): value is Record<string, unknown> => typeof value === 'object' && value !== null && !Array.isArray(value);

function isNode(value: unknown): value is GuidePictureNode {
  if (!isRecord(value) || typeof value.t !== 'string') return false;
  if (value.a !== undefined && (!isRecord(value.a) || Object.values(value.a).some((entry) => typeof entry !== 'string'))) return false;
  if (value.c !== undefined && (!Array.isArray(value.c) || !value.c.every(isNode))) return false;
  return value.s === undefined || typeof value.s === 'string';
}

/** The stored picture when it has the shape of one for this example; the picture lists are applied when it is drawn. */
export function parseGuidePicture(value: unknown, exampleId: string): GuidePictureData | null {
  if (!isRecord(value) || value.exampleId !== exampleId || typeof value.viewBox !== 'string') return null;
  return Array.isArray(value.nodes) && value.nodes.every(isNode)
    ? { exampleId, viewBox: value.viewBox, nodes: value.nodes } : null;
}

export async function loadGuidePicture(exampleId: string): Promise<GuidePictureData | null> {
  if (!isGuidePictureId(exampleId)) return null;
  try {
    return parseGuidePicture((await LOADERS[exampleId]()).default, exampleId);
  } catch {
    return null;
  }
}
