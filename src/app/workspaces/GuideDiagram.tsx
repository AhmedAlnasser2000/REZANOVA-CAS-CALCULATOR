// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { GuideArticle } from '../../types/calculator';

type Diagram = NonNullable<GuideArticle['sections'][number]['diagram']>;
const captions = {
  distance: 'The numbers −2 and 4 are each three units from 1.',
  axis: 'At a = 2 the vertex lies on the horizontal axis, one unit left of the origin.',
  interval: 'Closed dots include both endpoints. The heavy line marks all values from −2 to 2.',
  slope: 'The tangent gives the slope of a primitive at one point. That slope is the integrand there.',
};

export function GuideDiagram({ kind }: { kind: Diagram }) {
  const label = captions[kind];
  return <figure className="guide-figure">
    <svg viewBox="0 0 360 136" role="img" aria-label={label}>
      <g stroke="currentColor" fill="none" strokeWidth="1.5">
        {kind === 'distance' ? <>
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
        {kind === 'distance' ? <>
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
