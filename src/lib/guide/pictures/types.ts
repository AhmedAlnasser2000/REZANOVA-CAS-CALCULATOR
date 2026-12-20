// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

/**
 * A drawn picture of a graph example (GUIDE8): what Graphing's own SVG renderer drew for the example, kept as
 * data. Only the elements and attributes below are ever drawn; colours are never stored, only a series (the
 * curve's palette slot) and a role (grid, axis, tick, curve...), which the Guide's stylesheet colours from theme
 * tokens. No scripts, styles, links or event handlers can be expressed.
 */
export const GUIDE_PICTURE_TAGS = ['g', 'path', 'circle', 'ellipse', 'line', 'text'] as const;
export type GuidePictureTag = (typeof GUIDE_PICTURE_TAGS)[number];

/** Graph's five palette colours, in its own order (graph-blue, green, violet, orange, cyan). */
export const GUIDE_PICTURE_SERIES = ['1', '2', '3', '4', '5'] as const;

export const GUIDE_PICTURE_ROLES = [
  'grid-minor', 'grid-major', 'grid-axis', 'grid-spoke', 'grid-circle', 'tick',
  'region', 'curve', 'point', 'point-open', 'asymptote', 'asymptote-label',
] as const;

const NUMBER = /^-?\d+(?:\.\d+)?(?:e-?\d+)?$/u;
const NUMBERS = /^-?\d+(?:\.\d+)?(?: -?\d+(?:\.\d+)?)*$/u;
const PATH = /^[MLZ0-9 .-]*$/u;
const MATRIX = /^matrix\(-?\d+(?:\.\d+)?(?:e-?\d+)?(?: -?\d+(?:\.\d+)?(?:e-?\d+)?){5}\)$/u;

/** Every attribute a picture may carry, each with the values it accepts. */
export const GUIDE_PICTURE_ATTRIBUTES: Readonly<Record<string, (value: string) => boolean>> = {
  d: (value) => PATH.test(value),
  cx: (value) => NUMBER.test(value), cy: (value) => NUMBER.test(value), r: (value) => NUMBER.test(value),
  rx: (value) => NUMBER.test(value), ry: (value) => NUMBER.test(value),
  x: (value) => NUMBER.test(value), y: (value) => NUMBER.test(value),
  x1: (value) => NUMBER.test(value), y1: (value) => NUMBER.test(value),
  x2: (value) => NUMBER.test(value), y2: (value) => NUMBER.test(value),
  dx: (value) => NUMBER.test(value), dy: (value) => NUMBER.test(value),
  'text-anchor': (value) => value === 'start' || value === 'middle' || value === 'end',
  transform: (value) => MATRIX.test(value),
  'stroke-dasharray': (value) => NUMBERS.test(value),
  'stroke-width': (value) => NUMBER.test(value),
  'fill-opacity': (value) => NUMBER.test(value),
  'fill-rule': (value) => value === 'evenodd' || value === 'nonzero',
  'stroke-opacity': (value) => NUMBER.test(value),
  'data-series': (value) => (GUIDE_PICTURE_SERIES as readonly string[]).includes(value),
  'data-role': (value) => (GUIDE_PICTURE_ROLES as readonly string[]).includes(value),
};

export function guidePictureTagAllowed(tag: string): tag is GuidePictureTag {
  return (GUIDE_PICTURE_TAGS as readonly string[]).includes(tag);
}

export function guidePictureAttributeAllowed(name: string, value: string) {
  return Object.hasOwn(GUIDE_PICTURE_ATTRIBUTES, name) && GUIDE_PICTURE_ATTRIBUTES[name]!(value);
}

export type GuidePictureNode = {
  t: GuidePictureTag;
  a?: Readonly<Record<string, string>>;
  c?: readonly GuidePictureNode[];
  /** Text of a text element; drawn as text, never as markup. */
  s?: string;
};

export type GuidePictureData = { exampleId: string; viewBox: string; nodes: readonly GuidePictureNode[] };
