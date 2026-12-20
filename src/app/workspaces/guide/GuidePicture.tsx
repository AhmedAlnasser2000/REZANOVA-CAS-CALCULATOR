// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { createElement, type ReactNode } from 'react';
import {
  guidePictureAttributeAllowed,
  guidePictureTagAllowed,
  type GuidePictureData,
  type GuidePictureNode,
} from '../../../lib/guide/pictures/types';

/** The SVG attribute names React expects for the hyphenated ones a picture stores. */
const REACT_NAMES: Readonly<Record<string, string>> = {
  'text-anchor': 'textAnchor', 'stroke-dasharray': 'strokeDasharray', 'stroke-width': 'strokeWidth',
  'fill-opacity': 'fillOpacity', 'fill-rule': 'fillRule', 'stroke-opacity': 'strokeOpacity',
};
const VIEW_BOX = /^0 0 \d+(?:\.\d+)? \d+(?:\.\d+)?$/u;

function draw(node: GuidePictureNode, key: number): ReactNode {
  if (!guidePictureTagAllowed(node.t)) return null;
  const props: Record<string, string | number> = { key };
  const classes: string[] = [];
  for (const [name, value] of Object.entries(node.a ?? {})) {
    if (typeof value !== 'string' || !guidePictureAttributeAllowed(name, value)) continue;
    if (name === 'data-role') classes.push(`guide-picture-${value}`);
    else if (name === 'data-series') classes.push(`guide-picture-series-${value}`);
    else props[REACT_NAMES[name] ?? name] = value;
  }
  if (classes.length > 0) props.className = classes.join(' ');
  const children = node.t === 'text'
    ? (typeof node.s === 'string' ? node.s : null)
    : (node.c ?? []).map(draw);
  return createElement(node.t, props, children);
}

/**
 * A graph example's result, drawn from stored picture data (GUIDE8) with React's own SVG elements: nothing in
 * the data can add an element or attribute outside the picture lists, and every colour comes from the theme.
 */
export function GuidePicture({ alt, data }: { alt: string; data: GuidePictureData }) {
  return <svg aria-label={alt} className="guide-picture" preserveAspectRatio="xMidYMid meet" role="img"
    viewBox={VIEW_BOX.test(data.viewBox) ? data.viewBox : '0 0 1 1'}>
    {data.nodes.map(draw)}
  </svg>;
}
