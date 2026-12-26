// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { ArrowLeftRight, ArrowRightToLine, Check, Infinity as InfinityIcon, Repeat, type LucideIcon } from 'lucide-react';
import { useMemo, useRef, useState, type KeyboardEvent as ReactKeyboardEvent } from 'react';
import type { GraphSliderPlayV1 } from '../../lib/graphing';
import { useLightDismiss } from '../../components/useLightDismiss';
import { useRaisedLayer } from '../../components/anchored-layer';
import { SLIDER_PLAY_MODES, SLIDER_PLAY_SPEEDS, sliderSpeedLabel, type SliderPlayMode } from './motion/slider-play';

const MODES: Record<SliderPlayMode, { label: string; hint: string; icon: LucideIcon }> = {
  'back-and-forth': { label: 'Back and forth', hint: 'Turns at each end', icon: ArrowLeftRight },
  repeat: { label: 'Repeat', hint: 'Starts again from the minimum', icon: Repeat },
  once: { label: 'Once', hint: 'Stops at the maximum', icon: ArrowRightToLine },
  indefinitely: { label: 'Indefinitely', hint: 'Keeps going; the maximum follows', icon: InfinityIcon },
};

/** The button beside Play that shows a slider's play mode and speed, and the menu that changes them. */
export function GraphSliderPlayOptions({ onChange, play, symbol }: {
  onChange: (play: GraphSliderPlayV1) => void;
  play: GraphSliderPlayV1;
  symbol: string;
}) {
  const [open, setOpen] = useState(false);
  const buttonRef = useRef<HTMLButtonElement>(null);
  const menuRef = useRef<HTMLDivElement>(null);
  const triggers = useMemo(() => [buttonRef], []);
  useLightDismiss({ open, onClose: () => setOpen(false), layerRef: menuRef, triggerRefs: triggers });
  useRaisedLayer({ open, onClose: () => setOpen(false), layerRef: menuRef, findButton: () => buttonRef.current, align: 'end', sheet: true });
  const Mode = MODES[play.mode].icon;

  const onKeyDown = (event: ReactKeyboardEvent<HTMLDivElement>) => {
    const items = [...event.currentTarget.querySelectorAll<HTMLElement>('[role="menuitemradio"]')];
    const index = items.indexOf(document.activeElement as HTMLElement);
    const focus = (next: number) => { event.preventDefault(); items[(next + items.length) % items.length]?.focus(); };
    if (event.key === 'ArrowDown' || event.key === 'ArrowRight') focus(index + 1);
    else if (event.key === 'ArrowUp' || event.key === 'ArrowLeft') focus(index < 0 ? items.length - 1 : index - 1);
    else if (event.key === 'Home') focus(0);
    else if (event.key === 'End') focus(items.length - 1);
  };

  return <div className="graph-slider-play-options">
    <button aria-expanded={open} aria-haspopup="menu" aria-label={`${symbol} play options`}
      className="graph-slider-play-state" onClick={(event) => {
        setOpen((value) => !value);
        // Opened from the keyboard: focus the chosen mode, as a menu button should.
        const container = event.currentTarget.parentElement;
        if (event.detail === 0) requestAnimationFrame(() => container?.querySelector<HTMLElement>('[aria-checked="true"]')?.focus());
      }} ref={buttonRef} title={`${MODES[play.mode].label}, ${sliderSpeedLabel(play.speed)}`} type="button">
      <Mode aria-hidden="true" size={13} /><span>{sliderSpeedLabel(play.speed)}</span>
    </button>
    {open ? <div aria-label={`${symbol} play options`} className="anchored-layer graph-slider-play-menu" onKeyDown={onKeyDown} ref={menuRef} role="menu">
      <div aria-label="Mode" className="graph-slider-play-modes" role="group">
        {SLIDER_PLAY_MODES.map((mode) => {
          const Icon = MODES[mode].icon;
          return <button aria-checked={play.mode === mode} className="graph-slider-play-mode" key={mode}
            onClick={() => onChange({ ...play, mode })} role="menuitemradio" type="button">
            <Icon aria-hidden="true" className="graph-slider-play-mode-icon" size={14} />
            <span><span className="graph-slider-play-mode-name">{MODES[mode].label}</span>
              <span className="graph-slider-play-mode-hint">{MODES[mode].hint}</span></span>
            {play.mode === mode ? <Check aria-hidden="true" className="graph-slider-play-mode-check" size={13} /> : null}
          </button>;
        })}
      </div>
      <div aria-label="Speed" className="graph-slider-play-speeds" role="group">
        <span aria-hidden="true" className="graph-slider-play-speeds-label">Speed</span>
        {SLIDER_PLAY_SPEEDS.map((speed) => <button aria-checked={play.speed === speed} className="graph-slider-play-speed"
          aria-label={`Speed ${sliderSpeedLabel(speed)}`} key={speed} onClick={() => onChange({ ...play, speed })}
          role="menuitemradio" type="button">{sliderSpeedLabel(speed)}</button>)}
      </div>
    </div> : null}
  </div>;
}
