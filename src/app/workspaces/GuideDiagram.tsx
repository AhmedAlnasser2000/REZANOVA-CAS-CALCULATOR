// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { GuideArticle } from '../../types/calculator';

type Diagram = NonNullable<GuideArticle['sections'][number]['diagram']>;
const captions = {
  distance: 'The numbers −2 and 4 are each three units from 1.',
  axis: 'At a = 2 the vertex lies on the horizontal axis, one unit left of the origin.',
  interval: 'Closed dots include both endpoints. The heavy line marks all values from −2 to 2.',
  slope: 'The tangent gives the slope of a primitive at one point. That slope is the integrand there.',
  'axis-balls': 'The balls of a 3D graph, each with the side it looks from, and the house button.',
};
/** The balls as a new 3D graph shows them: where each is drawn from the middle, and the side it looks from. */
const BALLS = [
  { axis: 'z', x: 0, y: -38, side: 'top', at: [0, -56, 'middle'] }, { axis: 'y', x: 30, y: -20, side: 'back', at: [48, -21, 'start'] },
  { axis: 'x', x: 36, y: 16, side: 'right', at: [54, 25, 'start'] }, { axis: '', x: -36, y: -16, side: 'left', at: [-48, -15, 'end'] },
  { axis: '', x: -30, y: 20, side: 'front', at: [-42, 29, 'end'] }, { axis: '', x: 0, y: 38, side: 'bottom', at: [0, 62, 'middle'] },
] as const;

export function GuideDiagram({ kind }: { kind: Diagram }) {
  const label = captions[kind];
  return <figure className="guide-figure">
    <svg viewBox="0 0 360 136" role="img" aria-label={label}>
      <g stroke="currentColor" fill="none" strokeWidth="1.5">
        {kind === 'axis-balls' ? <>
          <g transform="translate(112 69)">
            {BALLS.map(({ axis, x, y, side }) => {
              // The line ends at the ball's edge.
              const reach = 1 - 12 / Math.hypot(x, y);
              return <g key={side}>{axis ? <path className="guide-highlight" strokeWidth="2.5" d={`M0 0L${x * reach} ${y * reach}`} /> : null}
                <circle className={axis ? 'guide-highlight' : undefined} cx={x} cy={y} r={axis ? 11 : 6} strokeWidth={axis ? 2.5 : 1.5} /></g>;
            })}
          </g>
          <rect x="262" y="38" width="36" height="36" rx="8" />
          <path d="M270 57L280 48L290 57M273 55V65H287V55" strokeLinejoin="round" />
        </> : kind === 'distance' ? <>
          <path d="M14 80H346M180 72v16" />
          <path className="guide-highlight" strokeWidth="3" d="M54 72V48H306V72M180 48V72" />
          {[54,306].map(x => <circle key={x} cx={x} cy="80" r="5" fill="currentColor" />)}
        </> : kind === 'interval' ? <>
          <path d="M14 65H346M180 59v12" />
          <path d="M64 65H296" strokeWidth="6" className="guide-highlight" />
          {[64,296].map(x => <circle key={x} cx={x} cy="65" r="6" fill="currentColor" />)}
        </> : kind === 'axis' ? <>
          <path d="M10 108H350M224 8V128" />
          <path className="guide-highlight" strokeWidth="3" d="M30 9Q150 207 270 9" />
          <circle cx="150" cy="108" r="4" fill="currentColor" />
        </> : <>
          <path d="M20 115H340M40 125V8" />
          <path className="guide-highlight" strokeWidth="3" d="M40 115Q180 115 320 17" />
          <path d="M90 122L285 53.75" strokeDasharray="5 3" />
          <circle cx="180" cy="90.5" r="4" fill="currentColor" />
        </>}
      </g>
      <g fill="currentColor" fontSize="14" textAnchor="middle">
        {kind === 'axis-balls' ? <>
          <g transform="translate(112 69)">{BALLS.map(({ axis, x, y, side, at: [left, top, anchor] }) => <g key={side}>
            <text x={left} y={top} textAnchor={anchor}>{side}</text>{axis ? <text x={x} y={y + 4.5}>{axis}</text> : null}
          </g>)}</g>
          <text x="280" y="96">first view</text>
        </> : kind === 'distance' ? <>
          <text x="54" y="106">−2</text><text x="180" y="106">1</text><text x="306" y="106">4</text>
          <text x="117" y="38">3</text><text x="243" y="38">3</text>
        </> : kind === 'interval' ? <><text x="64" y="92">−2</text><text x="180" y="92">0</text><text x="296" y="92">2</text></>
          : kind === 'axis' ? <><text x="150" y="129">−1</text><text x="235" y="129">0</text><text x="324" y="102">x</text></>
          : <text x="138" y="66">tangent</text>}
      </g>
    </svg>
    <figcaption>{label}</figcaption>
  </figure>;
}
