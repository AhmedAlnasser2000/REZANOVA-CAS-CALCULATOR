// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { createContext, useContext, useEffect, useMemo, useState } from 'react';
import { viewInputName, type KeyboardLayout, type ViewActionId, type ViewBindings } from '../../../lib/graphing/three-controls/bindings';
import { DEFAULT_GRAPH_THREE_CONTROLS, graphThreeControls, type GraphThreeControlsSetting } from '../../../lib/graphing/three-controls/setting';

type Source = {
  setting: GraphThreeControlsSetting;
  /** Opens the settings where the controls are changed; absent outside the app's own pages. */
  onChangeControls?: () => void;
};
/** The person's 3D controls, from Settings to every 3D graph. */
export const GraphThreeControlsContext = createContext<Source>({ setting: DEFAULT_GRAPH_THREE_CONTROLS });

export function useGraphThreeControls() {
  const { setting, onChangeControls } = useContext(GraphThreeControlsContext);
  const controls = useMemo(() => graphThreeControls(setting), [setting]);
  return { controls, onChangeControls };
}

type LayoutSource = { keyboard?: { getLayoutMap?: () => Promise<KeyboardLayout> } };
/** The letters printed on this keyboard, where the browser tells (Chrome and Edge); null elsewhere. */
export function useKeyboardLayout() {
  const [layout, setLayout] = useState<KeyboardLayout | null>(null);
  useEffect(() => {
    let live = true;
    (navigator as LayoutSource).keyboard?.getLayoutMap?.().then((map) => { if (live) setLayout(map); }).catch(() => {});
    return () => { live = false; };
  }, []);
  return layout;
}

/** "Left drag to turn · Right drag to move · Scroll to zoom", in the person's own controls. */
export function viewControlsHint(bindings: ViewBindings, touch: boolean) {
  if (touch) return 'Drag turns · pinch zooms · two fingers move · tap reads a point';
  return ([['turn', 'turn'], ['move', 'move'], ['zoom', 'zoom']] as const).filter(([id]) => bindings[id].length > 0)
    .map(([id, word]) => `${viewInputName(bindings[id][0]!)} to ${word}`).join(' · ');
}
/** What the keys do while walking. */
export function walkHint(bindings: ViewBindings, layout: KeyboardLayout | null) {
  const name = (id: ViewActionId) => (bindings[id][0] ? viewInputName(bindings[id][0], layout) : '–');
  // Walking, whatever turns the graph looks around instead.
  const looks = bindings.look[0] ?? bindings.turn[0]; const look = looks ? ` ${viewInputName(looks)} to look,` : '';
  return `Walking: ${name('walkForward')} ${name('walkLeft')} ${name('walkBack')} ${name('walkRight')} to go, ${name('walkUp')} and ${name('walkDown')} to rise and sink,${look} Shift to go faster, Esc to leave`;
}
