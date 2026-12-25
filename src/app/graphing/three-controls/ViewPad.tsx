// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { ChevronDown, ChevronLeft, ChevronRight, ChevronUp, Minus, Plus, type LucideIcon } from 'lucide-react';
import { useEffect } from 'react';
import type { ViewActionId } from '../../../lib/graphing/three-controls/bindings';
import type { ThreeViewController } from './view-controller';

const BUTTONS: ReadonlyArray<{ id: ViewActionId; label: string; icon: LucideIcon; place: string }> = [
  { id: 'zoomOut', label: 'Zoom out', icon: Minus, place: '1 / 1' }, { id: 'turnUp', label: 'Tip up', icon: ChevronUp, place: '1 / 2' }, { id: 'zoomIn', label: 'Zoom in', icon: Plus, place: '1 / 3' },
  { id: 'turnLeft', label: 'Turn left', icon: ChevronLeft, place: '2 / 1' }, { id: 'turnDown', label: 'Tip down', icon: ChevronDown, place: '2 / 2' }, { id: 'turnRight', label: 'Turn right', icon: ChevronRight, place: '2 / 3' },
];

/** Buttons that turn and zoom while they are held, for anyone who does not drag. A press from the keyboard makes one step. */
export function ViewPad({ controller }: { controller: ThreeViewController }) {
  // A button that goes away while it is held never says that it was let go.
  useEffect(() => () => controller.letGoButtons(), [controller]);
  return <div aria-label="Turn and zoom" className="graph-view-pad" data-view-control="" role="group">
    {BUTTONS.map(({ id, label, icon: Icon, place }) => <button aria-label={label} key={id} onClick={(event) => { if (event.detail === 0) controller.nudge(id); }}
      onLostPointerCapture={() => controller.letGo(id)} onPointerCancel={() => controller.letGo(id)} onPointerDown={(event) => {
        if (event.button !== 0) return; event.currentTarget.setPointerCapture?.(event.pointerId); controller.press(id);
      }} onPointerUp={() => controller.letGo(id)} style={{ gridArea: place }} title={label} type="button"><Icon aria-hidden="true" size={18} /></button>)}
  </div>;
}
