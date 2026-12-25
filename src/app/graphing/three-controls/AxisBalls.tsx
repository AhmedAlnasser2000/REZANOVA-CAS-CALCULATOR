// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { useImperativeHandle, useState, type Ref } from 'react';
import { basis, dot, type Vec, type View, type ViewSide } from './view-camera';

export type AxisBallsHandle = { show: (view: View) => void };

const AXES: ReadonlyArray<{ side: ViewSide; name: string; axis: Vec; colour: 'x' | 'y' | 'z' }> = [
  { side: 'right', name: 'x', axis: [1, 0, 0], colour: 'x' }, { side: 'back', name: 'y', axis: [0, 1, 0], colour: 'y' }, { side: 'top', name: 'z', axis: [0, 0, 1], colour: 'z' },
  { side: 'left', name: '', axis: [-1, 0, 0], colour: 'x' }, { side: 'front', name: '', axis: [0, -1, 0], colour: 'y' }, { side: 'bottom', name: '', axis: [0, 0, -1], colour: 'z' },
];
const RADIUS = 34;

/** The three axes as balls in a corner of the graph: they turn with it, and a click looks along one. */
export function AxisBalls({ handle, onFace, view: first }: { handle: Ref<AxisBallsHandle>; onFace: (side: ViewSide) => void; view: View }) {
  const [{ az, el }, setView] = useState<Pick<View, 'az' | 'el'>>(first);
  useImperativeHandle(handle, () => ({ show(view) { setView((now) => (now.az === view.az && now.el === view.el ? now : { az: view.az, el: view.el })); } }), []);
  // The nearest ball is drawn last, over the others.
  const { r, u, b } = basis({ az, el }); const order = sorted({ az, el });
  // What points away is fainter, but a letter keeps a contrast of 4.5 and a small ball one of 3 on every background.
  return <svg aria-label="Look along an axis" className="graph-axis-balls" data-view-control="" role="group" viewBox="-52 -52 104 104">
    {order.map(({ side, name, axis, colour }) => {
      const x = RADIUS * dot(axis, r); const y = -RADIUS * dot(axis, u); const label = `Look from the ${side}`;
      return <g aria-label={label} className={`is-${colour}`} key={side} onClick={() => onFace(side)} onKeyDown={(event) => {
        if (event.key === 'Enter' || event.key === ' ') { event.preventDefault(); onFace(side); }
      }} opacity={1 - (name ? 0.15 : 0.3) * (1 - dot(axis, b)) / 2} role="button" tabIndex={0} transform={`translate(${x.toFixed(1)} ${y.toFixed(1)})`}>
        <title>{label}</title>
        {name ? <line x1={-x} x2={0} y1={-y} y2={0} /> : null}
        <circle className={name ? 'graph-axis-ball' : 'graph-axis-ball is-far'} r={name ? 10 : 6} />
        <circle className="graph-axis-reach" r={13} />
        {name ? <text dy={4.5} textAnchor="middle">{name}</text> : null}
      </g>;
    })}
  </svg>;
}

function sorted(view: Pick<View, 'az' | 'el'>) { const { b } = basis(view); return [...AXES].sort((left, right) => dot(left.axis, b) - dot(right.axis, b)); }
