// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { ArrowUpDown, Crosshair, Gauge, Hand, Mouse, Rotate3d, Search, Wind, X, type LucideIcon } from 'lucide-react';
import { useEffect, useId, useRef, useState, type KeyboardEvent, type PointerEvent, type ReactNode } from 'react';
import { SettingsSwitch } from '../../../components/SettingsSwitch';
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

type Props = { setting: GraphThreeControlsSetting; onChange: (setting: GraphThreeControlsSetting) => void };
type Asking = { id: ViewActionId; note?: string; offer?: { input: string; other: ViewActionId } };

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
  const give = (id: ViewActionId, input: string) => { onChange(withViewBindings(setting, giveViewInput(bindings, id, input))); done(id); };
  const take = (id: ViewActionId, input: string) => { const other = viewInputClash(bindings, id, input); if (other) setAsking({ id, offer: { input, other } }); else give(id, input); };
  const choose = <K extends keyof ViewFeel>(name: K, value: ViewFeel[K]) => onChange(withViewFeel(setting, name, value));
  const toggle = (label: string, about: string, icon: LucideIcon, checked: boolean, change: (checked: boolean) => void) => (
    <Row about={about} icon={icon} label={label}><SettingsSwitch checked={checked} className="settings-page-toggle" label={label} onChange={change} /></Row>);
  const either = <K extends 'turnAbout' | 'zoomToward'>(name: K, label: string, icon: LucideIcon, options: ReadonlyArray<{ value: ViewFeel[K]; label: string }>) => (
    <Row icon={icon} label={label}><div aria-label={label} className="settings-page-segmented" role="group">
      {options.map((option) => <button aria-pressed={option.value === feel[name]} className={option.value === feel[name] ? 'is-active' : ''} key={option.label}
        onClick={() => choose(name, option.value)} type="button">{option.label}</button>)}
    </div></Row>);
  const speed = (name: 'turnSpeed' | 'zoomSpeed', label: string) => <Row icon={Gauge} label={label}><div className="settings-page-scale-control">
    <input aria-label={label} aria-valuetext={`${feel[name]} times`} max={VIEW_SPEED.maximum} min={VIEW_SPEED.minimum} onChange={(event) => choose(name, Number(event.currentTarget.value))}
      step={VIEW_SPEED.step} type="range" value={feel[name]} /><strong>{feel[name]}×</strong>
  </div></Row>;

  return <>
    <section className="settings-page-card" data-testid="graph-controls-settings">
      <div className="settings-page-card-heading"><span>Graphing</span><h2>3D controls</h2></div>
      <fieldset className="graph-control-sets"><legend>Start from</legend>
        {VIEW_SETS.map(({ id, name, about }) => <label key={id}>
          <input aria-describedby={`${ids}-${id}`} aria-label={name} checked={setting.set === id} name={`${ids}-set`} ref={setting.set === id ? chosen : undefined} onChange={() => { setAsking(null); onChange({ ...setting, set: id }); }} type="radio" value={id} />
          <span><strong>{name}</strong><small id={`${ids}-${id}`}>{about}</small></span>
        </label>)}
      </fieldset>
      {viewControlsChanged(setting) ? <button className="settings-page-secondary-action graph-control-undo" onClick={() => { setAsking(null); onChange(withoutViewChanges(setting)); chosen.current?.focus(); }} type="button">Undo my changes</button> : null}
    </section>
    <section className="settings-page-card">
      <div className="settings-page-card-heading"><span>3D controls</span><h2>How it feels</h2></div>
      <div className="settings-page-card-body">
        {speed('turnSpeed', 'Turning speed')}
        {speed('zoomSpeed', 'Zoom speed')}
        {either('turnAbout', 'Turn about', Rotate3d, [{ value: 'middle', label: 'Middle of the picture' }, { value: 'pointer', label: 'Point under the pointer' }])}
        {either('zoomToward', 'Zoom toward', Search, [{ value: 'pointer', label: 'Point under the pointer' }, { value: 'middle', label: 'Middle of the picture' }])}
        {toggle('Glide', 'The graph goes on moving for a moment after you let go.', Wind, feel.glide, (on) => choose('glide', on))}
        {toggle('Turning point', 'Shows a dot where the graph turns about.', Crosshair, feel.dot, (on) => choose('dot', on))}
        {toggle('Arrow buttons', 'Shows buttons on the graph that turn and zoom.', Hand, feel.pad, (on) => choose('pad', on))}
        {toggle('Reverse up and down', 'Dragging down tips the top away from you.', ArrowUpDown, feel.tip === 'against', (on) => choose('tip', on ? 'against' : 'with'))}
        {toggle('Reverse scrolling', 'Scrolling up goes away instead of closer.', Mouse, feel.scroll === 'reversed', (on) => choose('scroll', on ? 'reversed' : 'normal'))}
      </div>
    </section>
    <section className="settings-page-card">
      <div className="settings-page-card-heading"><span>3D controls</span><h2>What does what</h2></div>
      <p className="settings-page-hint">Keys work once you have clicked the graph.{isTouchScreen() ? ' On a touch screen one finger always turns, and two move and zoom.' : ''}</p>
      {VIEW_ACTION_GROUPS.map((group) => <section aria-label={group.name} className="graph-control-group" key={group.name}>
        <h3>{group.name}</h3>
        {group.actions.map(({ id }) => { const action = viewAction(id); const mine = asking?.id === id ? asking : null; return <div aria-label={action.name} className="graph-control" key={id} role="group">
          <span className="graph-control-name">{action.name}{action.hint ? <small>{action.hint}</small> : null}</span>
          <span className="graph-control-inputs">
            {bindings[id].map((input) => { const name = viewInputName(input, layout); return <span className="graph-control-input" key={input}>{name}
              <button aria-label={`Remove ${name} from ${action.name}`} onClick={() => { onChange(withViewBindings(setting, { ...bindings, [id]: bindings[id].filter((entry) => entry !== input) })); done(id); }}
                title={`Remove ${name} from ${action.name}`} type="button"><X aria-hidden="true" size={14} /></button></span>; })}
            {bindings[id].length === 0 ? <span className="graph-control-none">Not set</span> : null}
            <button aria-expanded={mine !== null} aria-label={mine ? `Stop adding to ${action.name}` : `Add to ${action.name}`} className="graph-control-add" onClick={() => setAsking(mine ? null : { id })}
              ref={(button) => { if (button) adders.current.set(id, button); else adders.current.delete(id); }} type="button">{mine ? 'Cancel' : 'Add'}</button>
          </span>
          {mine?.offer ? <Offer action={action} layout={layout} offer={mine.offer} onLeave={() => done(id)} onTake={() => give(id, mine.offer!.input)} /> : null}
          {mine && !mine.offer ? <Listener action={action} note={mine.note} onLeave={() => done(id)} onNote={(note) => setAsking({ id, note })} onTake={(input) => take(id, input)} /> : null}
        </div>; })}
      </section>)}
    </section>
  </>;
}

function Row({ about, children, icon: Icon, label }: { about?: string; children: ReactNode; icon: LucideIcon; label: string }) {
  return <div className="settings-page-row"><div className="settings-page-row-label"><Icon aria-hidden="true" size={17} /><span>{label}</span>{about ? <small>{about}</small> : null}</div>
    <div className="settings-page-row-control">{children}</div></div>;
}

/** The input does something else already: it is moved only when the person says so. */
function Offer({ action, layout, offer, onLeave, onTake }: { action: ViewAction; layout: KeyboardLayout | null; offer: { input: string; other: ViewActionId }; onLeave: () => void; onTake: () => void }) {
  const first = useRef<HTMLButtonElement | null>(null); useEffect(() => { first.current?.focus(); }, []);
  return <div className="graph-control-ask" onKeyDown={(event) => { if (event.key === 'Escape') { event.stopPropagation(); onLeave(); } }}>
    <p role="status">{viewInputName(offer.input, layout)} is now “{viewAction(offer.other).name}”.</p>
    <div><button className="settings-page-secondary-action" onClick={onTake} ref={first} type="button">Use it for “{action.name}”</button>
      <button className="settings-page-secondary-action" onClick={onLeave} type="button">Leave it</button></div>
  </div>;
}

/** Waits for the hand to show the input it wants. */
function Listener({ action, note, onLeave, onNote, onTake }: { action: ViewAction; note: string | undefined; onLeave: () => void; onNote: (note: string) => void; onTake: (input: string) => void }) {
  const box = useRef<HTMLDivElement | null>(null); const pressed = useRef<string | null>(null); const mouse = action.takes.find(isMouse);
  const words = action.takes.map((kind) => HOW[kind]); const line = words.length > 1 ? `${words.slice(0, -1).join(', ')} or ${words.at(-1)}` : words[0]!;
  useEffect(() => { box.current?.focus(); }, []);
  // The page must not scroll or zoom under it, which only a listener of this kind may prevent.
  useEffect(() => {
    const host = box.current; if (!host || !action.takes.includes('scroll')) return undefined;
    const onWheel = (event: WheelEvent) => {
      event.preventDefault(); const input = scrollInput(event);
      if (input.endsWith('pinch') && !action.takes.includes('pinch')) onNote('A pinch can only zoom.'); else onTake(input);
    };
    host.addEventListener('wheel', onWheel, { passive: false }); return () => host.removeEventListener('wheel', onWheel);
  }, [action, onNote, onTake]);
  const onKeyDown = (event: KeyboardEvent) => {
    event.stopPropagation(); if (event.key === 'Escape') { onLeave(); return; } if (event.key === 'Tab') return; event.preventDefault();
    if (!action.takes.includes('key')) { onNote('This one takes no key. The list under Keys has its own actions.'); return; } const read = keyToStore({ code: event.code, key: event.key, ctrlKey: event.ctrlKey, altKey: event.altKey, shiftKey: event.shiftKey, metaKey: event.metaKey });
    if ('refuse' in read) onNote(read.refuse); else if ('input' in read) onTake(read.input);
  };
  const onPointerDown = (event: PointerEvent) => {
    if (!mouse) return; event.preventDefault(); if (mouse === 'double' && event.button !== 0) { pressed.current = null; onNote('A double-click uses the left button.'); return; }
     box.current?.focus(); box.current?.setPointerCapture?.(event.pointerId); pressed.current = mouseInput(mouse, event);
  };
  return <div aria-label={`New input for ${action.name}`} className="graph-control-ask is-listening" onContextMenu={(event) => event.preventDefault()} onKeyDown={onKeyDown} onPointerDown={onPointerDown}
    onPointerUp={(event) => { if (event.button === 2) swallowNextMenu(event.currentTarget); if (pressed.current) onTake(pressed.current); }} ref={box} role="group" tabIndex={0}>
    <p role="status">{line[0]!.toUpperCase()}{line.slice(1)}.{mouse ? ' You can hold Ctrl, Alt or Shift too.' : ''}</p>
    <small aria-live="polite">{note ?? 'Esc leaves it as it is.'}</small>
  </div>;
}
