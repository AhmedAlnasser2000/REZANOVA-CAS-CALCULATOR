// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { X } from 'lucide-react';
import { useEffect, useId, useRef, useState, type KeyboardEvent, type PointerEvent } from 'react';
import {
  giveViewInput, keyToStore, mouseInput, scrollInput, VIEW_ACTION_GROUPS, VIEW_SETS, VIEW_SPEED, viewAction, viewInputClash, viewInputName,
  type KeyboardLayout, type ViewAction, type ViewActionId, type ViewFeel, type ViewInputKind,
} from '../../../lib/graphing/three-controls/bindings';
import {
  graphThreeControls, viewControlsChanged, withoutViewChanges, withViewBindings, withViewFeel, type GraphThreeControlsSetting,
} from '../../../lib/graphing/three-controls/setting';
import { isTouchScreen } from '../../../lib/device/phone';
import { useKeyboardLayout } from '../../graphing/three-controls/controls-context';
import { swallowNextMenu } from '../../graphing/three-controls/next-menu';
import { SegmentedControl, SettingsRow, SettingsSection, ToggleRow } from './rows';

type Props = { setting: GraphThreeControlsSetting; onChange: (setting: GraphThreeControlsSetting) => void };
/** The row that waits for an input (`id`), and what stands in it. `offer`: another row uses the input. `wrong`: the row
    cannot take what was pressed, a key or the mouse. */
type Asking = { id: ViewActionId; note?: string; offer?: { input: string; to: ViewActionId; other: ViewActionId }; wrong?: { key: string } | 'mouse' | 'pinch' };

/** What a key can do of a row that takes the mouse only, and the question that asks which. */
const WITH_KEYS: Partial<Record<ViewActionId, { ask: (key: string) => string; actions: readonly ViewActionId[] }>> = {
  turn: { ask: (key) => `A key turns the graph one way. Which way should ${key} turn it?`, actions: ['turnLeft', 'turnRight', 'turnUp', 'turnDown'] },
  move: { ask: (key) => `A key moves the graph one way. Which way should ${key} move it?`, actions: ['moveLeft', 'moveRight', 'moveUp', 'moveDown'] },
  zoom: { ask: (key) => `A key zooms in or out. Which should ${key} do?`, actions: ['zoomIn', 'zoomOut'] },
  look: { ask: (key) => `While you walk, a key takes you one way. Which way should ${key} take you?`, actions: ['walkForward', 'walkBack', 'walkLeft', 'walkRight', 'walkUp', 'walkDown'] },
  pick: { ask: (key) => `A key cannot read a point, but it can bring one to the middle. Should ${key} do that?`, actions: ['centre'] },
};
/** The other way round: the row where the mouse does it. */
const WITH_MOUSE: Partial<Record<ViewActionId, { ask: string; action: ViewActionId }>> = Object.fromEntries(([
  ['turn', 'Turning'], ['move', 'Moving'], ['zoom', 'Zooming'],
] as const).flatMap(([action, doing]) => WITH_KEYS[action]!.actions.map((id) => [id, { ask: `${doing} with the mouse has its own row, ${viewAction(action).name}.`, action }])));

const HOW: Record<ViewInputKind, string> = {
  drag: 'hold a mouse button here and let go', click: 'click here', double: 'click here', scroll: 'scroll here', pinch: 'pinch here', key: 'press a key',
};
const isMouse = (kind: ViewInputKind): kind is 'drag' | 'click' | 'double' => kind === 'drag' || kind === 'click' || kind === 'double';

/** The controls of 3D graphs: a ready set to start from, how it feels, and what does what. */
export function GraphControlsPanel({ setting, onChange }: Props) {
  const { bindings, feel } = graphThreeControls(setting); const layout = useKeyboardLayout(); const ids = useId();
  const [asking, setAsking] = useState<Asking | null>(null); const adders = useRef(new Map<ViewActionId, HTMLButtonElement>());
  /** The question is over: back to the button that asked it. */
  const done = (id: ViewActionId) => { setAsking(null); adders.current.get(id)?.focus(); };
  /** The chosen set, where the focus goes when the button that had it is gone. */
  const chosen = useRef<HTMLInputElement | null>(null);
  /** Said where the input went, when that is another row than the one that asked. */
  const [said, setSaid] = useState<{ id: ViewActionId; text: string } | null>(null);
  const give = (id: ViewActionId, input: string, to = id) => {
    onChange(withViewBindings(setting, giveViewInput(bindings, to, input))); done(id);
    if (to !== id) setSaid({ id, text: `${viewInputName(input, layout)} is now “${viewAction(to).name}”, under ${VIEW_ACTION_GROUPS.find((group) => group.actions.some((action) => action.id === to))!.name}.` });
  };
  const take = (id: ViewActionId, input: string, to = id) => { const other = viewInputClash(bindings, to, input); if (other) setAsking({ id, offer: { input, to, other } }); else give(id, input, to); };
  const show = (id: ViewActionId) => { done(id); adders.current.get(id)?.scrollIntoView?.({ block: 'center' }); };
  const choose = <K extends keyof ViewFeel>(name: K, value: ViewFeel[K]) => onChange(withViewFeel(setting, name, value));
  const either = <K extends 'turnAbout' | 'zoomToward'>(name: K, label: string) => (
    <SettingsRow label={label}><SegmentedControl<ViewFeel[K]> getLabel={(option) => (option === 'middle' ? 'Middle of the picture' : 'Point under the pointer')} label={label}
      onChange={(value) => choose(name, value)} options={name === 'turnAbout' ? ['middle', 'pointer'] : ['pointer', 'middle']} value={feel[name]} /></SettingsRow>);
  const speed = (name: 'turnSpeed' | 'zoomSpeed', label: string) => <SettingsRow label={label}><div className="settings-page-scale-control">
    <input aria-label={label} aria-valuetext={`${feel[name]} times`} max={VIEW_SPEED.maximum} min={VIEW_SPEED.minimum} onChange={(event) => choose(name, Number(event.currentTarget.value))}
      step={VIEW_SPEED.step} type="range" value={feel[name]} /><strong>{feel[name]}×</strong>
  </div></SettingsRow>;

  return <>
    <SettingsSection testId="graph-controls-settings" title="3D controls">
      <fieldset className="graph-control-sets"><legend>Start from</legend>
        {VIEW_SETS.map(({ id, name, about }) => <label key={id}>
          <input aria-describedby={`${ids}-${id}`} aria-label={name} checked={setting.set === id} name={`${ids}-set`} ref={setting.set === id ? chosen : undefined} onChange={() => { setAsking(null); onChange({ ...setting, set: id }); }} type="radio" value={id} />
          <span><strong>{name}</strong><small id={`${ids}-${id}`}>{about}</small></span>
        </label>)}
      </fieldset>
      {viewControlsChanged(setting) ? <button className="settings-page-action graph-control-undo" onClick={() => { setAsking(null); onChange(withoutViewChanges(setting)); chosen.current?.focus(); }} type="button">Undo my changes</button> : null}
    </SettingsSection>
    <SettingsSection title="How it feels">
      {speed('turnSpeed', 'Turning speed')}
      {speed('zoomSpeed', 'Zoom speed')}
      {either('turnAbout', 'Turn about')}
      {either('zoomToward', 'Zoom toward')}
      <ToggleRow checked={feel.glide} hint="The graph goes on moving for a moment after you let go." label="Glide" onChange={(on) => choose('glide', on)} />
      <ToggleRow checked={feel.dot} hint="Shows a dot where the graph turns about." label="Turning point" onChange={(on) => choose('dot', on)} />
      <ToggleRow checked={feel.pad} hint="Shows buttons on the graph that turn and zoom." label="Arrow buttons" onChange={(on) => choose('pad', on)} />
      <ToggleRow checked={feel.tip === 'against'} hint="Dragging down tips the top away from you." label="Reverse up and down" onChange={(on) => choose('tip', on ? 'against' : 'with')} />
      <ToggleRow checked={feel.scroll === 'reversed'} hint="Scrolling up goes away instead of closer." label="Reverse scrolling" onChange={(on) => choose('scroll', on ? 'reversed' : 'normal')} />
    </SettingsSection>
    <SettingsSection title="Keys and mouse actions">
      <p className="settings-page-hint">Each row is something you can do to a 3D graph. Press Add to give it one more key or mouse action. Keys work once you have clicked the graph.{isTouchScreen() ? ' On a touch screen one finger always turns, and two move and zoom.' : ''}</p>
      {VIEW_ACTION_GROUPS.map((group) => <section aria-label={group.name} className="graph-control-group" key={group.name}>
        <h4>{group.name}</h4>
        {group.actions.map(({ id }) => { const action = viewAction(id); const mine = asking?.id === id ? asking : null; return <div aria-label={action.name} className="graph-control" key={id} role="group">
          <span className="graph-control-name">{action.name}{action.hint ? <small>{action.hint}</small> : null}</span>
          <span className="graph-control-inputs">
            {bindings[id].map((input) => { const name = viewInputName(input, layout); return <span className="graph-control-input" key={input}>{name}
              <button aria-label={`Remove ${name} from ${action.name}`} onClick={() => { onChange(withViewBindings(setting, { ...bindings, [id]: bindings[id].filter((entry) => entry !== input) })); done(id); }}
                title={`Remove ${name} from ${action.name}`} type="button"><X aria-hidden="true" size={14} /></button></span>; })}
            {bindings[id].length === 0 ? <span className="graph-control-none">Not set</span> : null}
            <button aria-expanded={mine !== null} aria-label={mine ? `Stop adding to ${action.name}` : `Add to ${action.name}`} className="graph-control-add" onClick={() => { setSaid(null); setAsking(mine ? null : { id }); }}
              ref={(button) => { if (button) adders.current.set(id, button); else adders.current.delete(id); }} type="button">{mine ? 'Cancel' : 'Add'}</button>
          </span>
          {said?.id === id ? <p className="graph-control-said" role="status">{said.text}</p> : null}
          {mine?.offer ? <Offer action={viewAction(mine.offer.to)} layout={layout} offer={mine.offer} onLeave={() => done(id)} onTake={() => give(id, mine.offer!.input, mine.offer!.to)} /> : null}
          {mine && !mine.offer ? <Listener action={action} asking={mine} layout={layout} onAsk={(now) => setAsking({ id, ...now })} onLeave={() => done(id)} onShow={show} onTake={(input, to) => take(id, input, to)} /> : null}
        </div>; })}
      </section>)}
    </SettingsSection>
  </>;
}

/** The input does something else already: it is moved only when the person says so. */
function Offer({ action, layout, offer, onLeave, onTake }: { action: ViewAction; layout: KeyboardLayout | null; offer: { input: string; other: ViewActionId }; onLeave: () => void; onTake: () => void }) {
  const first = useRef<HTMLButtonElement | null>(null); useEffect(() => { first.current?.focus(); }, []);
  return <div className="graph-control-ask" onKeyDown={(event) => { if (event.key === 'Escape') { event.stopPropagation(); onLeave(); } }}>
    <p role="status">{viewInputName(offer.input, layout)} is now “{viewAction(offer.other).name}”.</p>
    <div><button className="settings-page-action" onClick={onTake} ref={first} type="button">Use it for “{action.name}”</button>
      <button className="settings-page-action" onClick={onLeave} type="button">Leave it</button></div>
  </div>;
}

/** Waits for the hand to show the input it wants, and says what to do when the row cannot take it. */
function Listener({ action, asking, layout, onAsk, onLeave, onShow, onTake }: {
  action: ViewAction; asking: Asking; layout: KeyboardLayout | null; onAsk: (now: Pick<Asking, 'note' | 'wrong'>) => void; onLeave: () => void;
  onShow: (id: ViewActionId) => void; onTake: (input: string, to?: ViewActionId) => void;
}) {
  const box = useRef<HTMLDivElement | null>(null); const pressed = useRef<string | null>(null); const mouse = action.takes.find(isMouse); const keys = action.takes.includes('key');
  const words = action.takes.map((kind) => HOW[kind]); const how = words.length > 1 ? `${words.slice(0, -1).join(', ')}, or ${words.at(-1)}` : words[0]!;
  const only = !keys ? 'This row takes the mouse and trackpad only. ' : mouse ? '' : 'This row takes keys only. ';
  useEffect(() => { box.current?.focus(); }, []);
  // The page must not scroll or zoom under it, which only a listener of this kind may prevent.
  useEffect(() => {
    const host = box.current; if (!host || !action.takes.includes('scroll')) return undefined;
    const onWheel = (event: WheelEvent) => {
      event.preventDefault(); const input = scrollInput(event);
      if (input.endsWith('pinch') && !action.takes.includes('pinch')) onAsk({ wrong: 'pinch' }); else onTake(input);
    };
    host.addEventListener('wheel', onWheel, { passive: false }); return () => host.removeEventListener('wheel', onWheel);
  }, [action, onAsk, onTake]);
  const onKeyDown = (event: KeyboardEvent) => {
    event.stopPropagation(); if (event.key === 'Escape') { onLeave(); return; } if (event.key === 'Tab' || event.target !== box.current) return; event.preventDefault();
    const read = keyToStore({ code: event.code, key: event.key, ctrlKey: event.ctrlKey, altKey: event.altKey, shiftKey: event.shiftKey, metaKey: event.metaKey });
    if ('refuse' in read) onAsk({ note: read.refuse }); else if ('input' in read) { if (keys) onTake(read.input); else onAsk({ wrong: { key: read.input } }); }
  };
  const inside = (event: { target: EventTarget }) => event.target instanceof Element && event.target.closest('button') !== null;
  const onPointerDown = (event: PointerEvent) => {
    if (!mouse || inside(event)) return; event.preventDefault(); if (mouse === 'double' && event.button !== 0) { pressed.current = null; onAsk({ note: 'A double-click uses the left button.' }); return; }
    box.current?.focus(); box.current?.setPointerCapture?.(event.pointerId); pressed.current = mouseInput(mouse, event);
  };
  /** A row of keys takes no mouse, and says so. */
  const onClick = (event: { target: EventTarget }) => { if (!mouse && !inside(event)) onAsk({ wrong: 'mouse' }); };
  const { note, wrong } = asking; const key = typeof wrong === 'object' ? wrong.key : null; const name = key === null ? '' : viewInputName(key, layout); const own = WITH_MOUSE[action.id];
  const choices = key === null ? undefined : WITH_KEYS[action.id]; const row = wrong === 'pinch' ? 'zoom' : wrong === 'mouse' ? own?.action : undefined;
  return <div aria-label={`New input for ${action.name}`} className="graph-control-ask is-listening" onAuxClick={onClick} onClick={onClick} onContextMenu={(event) => event.preventDefault()} onKeyDown={onKeyDown} onPointerDown={onPointerDown}
    onPointerUp={(event) => { if (event.button === 2) swallowNextMenu(event.currentTarget); if (pressed.current) onTake(pressed.current); }} ref={box} role="group" tabIndex={0}>
    <div role="status">{note || wrong ? <div className="graph-control-wrong">
      <strong>{note ?? (wrong === 'mouse' ? 'That was the mouse. This row takes keys only.' : wrong === 'pinch' ? 'A pinch can only zoom.' : `${name} is a key. This row takes the mouse and trackpad only.`)}</strong>
      {choices ? <span>{choices.ask(name)}</span> : null}{wrong === 'mouse' ? <span>{own?.ask ?? 'No mouse action does this.'}</span> : null}
    </div> : <p>{how[0]!.toUpperCase()}{how.slice(1)}.</p>}</div>
    {key !== null && choices ? <div>{choices.actions.map((to) => <button className="settings-page-action" key={to} onClick={() => onTake(key, to)} type="button">{viewAction(to).name}</button>)}</div> : null}
    {row ? <div><button className="settings-page-action" onClick={() => onShow(row)} type="button">Show that row</button></div> : null}
    <small>{note || wrong ? `Or ${how}.` : `${only}${mouse ? 'Ctrl, Alt or Shift may be held too.' : ''}`} Esc leaves it as it is.</small>
  </div>;
}
