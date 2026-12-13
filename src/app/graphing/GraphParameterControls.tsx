// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { Pause, Play } from 'lucide-react';
import { useCallback, useEffect, useLayoutEffect, useRef, useState, useSyncExternalStore } from 'react';
import type { GraphItemSpecV1, GraphSliderPlayV1 } from '../../lib/graphing';
import { GraphSliderPlayOptions } from './GraphSliderPlayOptions';
import { formatSliderValue, sliderGridDigits, snapSliderValue } from './motion/slider-grid';
import { createSliderPlayTrack, DEFAULT_SLIDER_PLAY, type SliderPlayTrack } from './motion/slider-play';
import { useGraphMotion } from './motion/useGraphLiveLane';

type Parameter = Extract<GraphItemSpecV1, { kind: 'parameter' }>['parameter'];
/** `step: null` removes the step: the slider becomes continuous. */
type Values = Partial<Pick<Parameter, 'value' | 'minimum' | 'maximum'>> & { step?: number | null; play?: GraphSliderPlayV1 };

/** The readout's digits before the track has been measured. */
const UNMEASURED_DIGITS = 2;

export function GraphParameterControls({ item, onSettle, onUpdate }: {
  item: Extract<GraphItemSpecV1, { kind: 'parameter' }>;
  onSettle: () => void;
  onUpdate: (values: Values) => boolean;
}) {
  const parameter = item.parameter;
  const motion = useGraphMotion();
  const [reducedMotion, setReducedMotion] = useState(false);
  useEffect(() => {
    if (typeof window.matchMedia !== 'function') return undefined;
    const query = window.matchMedia('(prefers-reduced-motion: reduce)');
    const sync = () => setReducedMotion(query.matches);
    sync(); query.addEventListener?.('change', sync);
    return () => query.removeEventListener?.('change', sync);
  }, []);

  // The track's width decides the grid a continuous slider moves on.
  const sliderRef = useRef<HTMLInputElement>(null);
  const [trackWidth, setTrackWidth] = useState(0);
  useLayoutEffect(() => {
    const slider = sliderRef.current;
    if (!slider) return undefined;
    const measure = () => setTrackWidth(slider.clientWidth);
    measure();
    if (typeof ResizeObserver !== 'function') return undefined;
    const observer = new ResizeObserver(measure);
    observer.observe(slider);
    return () => observer.disconnect();
  }, []);
  const digitsFor = (minimum: number, maximum: number) => (
    trackWidth >= 1 ? sliderGridDigits(minimum, maximum, trackWidth) : UNMEASURED_DIGITS
  );

  // While this slider moves, its knob and readout follow the live value; the saved value takes over at rest.
  const [liveValue, setLiveValue] = useState<number | null>(null);
  const movingRef = useRef(false);
  useEffect(() => motion?.subscribe((values) => {
    setLiveValue(values && parameter.symbol in values ? values[parameter.symbol]! : null);
  }), [motion, parameter.symbol]);
  const shown = liveValue ?? parameter.value;
  // Play indefinitely carries the maximum along with the value.
  const maximum = Math.max(parameter.maximum, shown);
  const digits = digitsFor(parameter.minimum, maximum);
  const grid = { minimum: parameter.minimum, maximum, digits, step: parameter.step };

  // Play. Whether a slider is playing belongs to the open page, not to the saved graph; its mode and speed are saved.
  const play = (parameter.version === 2 ? parameter.play : undefined) ?? DEFAULT_SLIDER_PLAY;
  const subscribePlaying = useCallback((listener: () => void) => motion?.subscribePlaying(listener) ?? (() => undefined), [motion]);
  const playing = useSyncExternalStore(subscribePlaying, () => motion?.isPlaying(parameter.symbol) ?? false);
  const trackRef = useRef<SliderPlayTrack | null>(null);
  /** The direction Play had when it last stopped: back and forth carries on the way it was going. */
  const directionRef = useRef<1 | -1>(1);
  const startPlay = (from: number) => {
    if (!motion) return;
    const track = createSliderPlayTrack({
      mode: play.mode, speed: play.speed, minimum: parameter.minimum, maximum: Math.max(parameter.maximum, from),
      start: from, direction: directionRef.current, digitsFor,
      ...(parameter.step === undefined ? {} : { step: parameter.step }),
    });
    trackRef.current = track;
    motion.play(parameter.symbol, track);
  };
  const pausePlay = () => {
    directionRef.current = trackRef.current?.land().direction ?? directionRef.current;
    motion?.pause(parameter.symbol);
    onSettle();
  };
  // A playing slider whose range, step, mode or speed changes carries on from where it is, under the new rule.
  const playRule = `${play.mode}|${play.speed}|${parameter.minimum}|${parameter.maximum}|${parameter.step ?? ''}|${trackWidth}`;
  const playRuleRef = useRef(playRule);
  useEffect(() => {
    if (playRuleRef.current === playRule) return;
    playRuleRef.current = playRule;
    if (!motion?.isPlaying(parameter.symbol) || movingRef.current) return;
    directionRef.current = trackRef.current?.land().direction ?? directionRef.current;
    startPlay(motion.values()?.[parameter.symbol] ?? parameter.value);
  });
  useEffect(() => {
    if (reducedMotion && motion?.isPlaying(parameter.symbol)) motion.pause(parameter.symbol);
  }, [motion, parameter.symbol, reducedMotion]);

  const move = (raw: number) => {
    const value = snapSliderValue(raw, grid);
    if (!motion) { onUpdate({ value }); return; }
    if (value === shown) return;
    // The hand has the slider; a playing slider waits for the release.
    if (playing) motion.holdPlay(parameter.symbol);
    movingRef.current = true;
    setLiveValue(value);
    motion.set(parameter.symbol, value);
  };
  /** The motion rests: the live value is committed. `always` also settles when nothing moved (Enter). */
  const rest = (always = false) => {
    if (motion && !movingRef.current && !always) return;
    movingRef.current = false;
    // A playing slider carries on from where the hand let go; it is saved when it is paused.
    if (motion?.isPlaying(parameter.symbol)) { startPlay(shown); return; }
    motion?.rest();
    onSettle();
  };

  // The Value field follows a moving slider too, unless it is being typed in.
  const readout = playing && parameter.step === undefined && digits >= 0
    // A gliding value is shown to the grid's digits; at rest the readout is exactly the value.
    ? shown.toFixed(Math.min(digits, 100)) : formatSliderValue(shown, digits);
  const valueFieldRef = useRef<HTMLInputElement>(null);
  useEffect(() => {
    const field = valueFieldRef.current;
    if (!field || liveValue === null || field === document.activeElement) return;
    field.value = playing && parameter.step === undefined && digits >= 0 ? readout : String(liveValue);
  }, [digits, liveValue, parameter.step, playing, readout]);

  const commitNumber = (key: 'value' | 'minimum' | 'maximum' | 'step', rawValue: string) => {
    // A value typed while the slider plays is where Play carries on from.
    if (key === 'value' && motion?.isPlaying(parameter.symbol)) {
      const value = Number(rawValue);
      if (rawValue.trim() !== '' && Number.isFinite(value)) startPlay(snapSliderValue(value, grid));
      return;
    }
    if (key === 'step' && rawValue.trim() === '') onUpdate({ step: null });
    else { const value = Number(rawValue); if (rawValue.trim() !== '' && Number.isFinite(value)) onUpdate({ [key]: value }); }
    onSettle();
  };
  return <div className="graph-parameter-controls" data-testid={`graph-parameter-${parameter.symbol}`}>
    <div className="graph-parameter-heading"><strong>{parameter.symbol}</strong>
      <span>{parameter.origin === 'authored-definition' ? 'Authored parameter' : 'Graph slider'}</span>
      <output aria-label={`${parameter.symbol} value`}>{readout}</output></div>
    <div className="graph-parameter-slider-row"><input aria-label={`${parameter.symbol} slider`}
      max={maximum} min={parameter.minimum} onBlur={() => { if (motion) rest(); }}
      onChange={(event) => move(event.currentTarget.valueAsNumber)}
      onKeyDown={(event) => {
        // An arrow key moves one step, or one grid step of a continuous slider.
        const direction = event.key === 'ArrowRight' || event.key === 'ArrowUp' ? 1
          : event.key === 'ArrowLeft' || event.key === 'ArrowDown' ? -1 : 0;
        if (direction === 0) return;
        event.preventDefault();
        move(shown + direction * (parameter.step ?? Number(`1e${-digits}`)));
      }}
      onKeyUp={(event) => { if (event.key === 'Enter') rest(true); else if (motion) rest(); }}
      onPointerUp={() => rest(!motion)} ref={sliderRef}
      step="any" type="range" value={shown} />
      <button aria-label={playing ? `Pause ${parameter.symbol}` : `Play ${parameter.symbol}`}
        className="graph-parameter-play" disabled={reducedMotion || !motion} onClick={() => {
          if (playing) pausePlay(); else startPlay(shown);
        }} title={reducedMotion ? 'Animation is disabled by reduced motion.' : undefined} type="button">
        {playing ? <Pause aria-hidden="true" size={14} /> : <Play aria-hidden="true" size={14} />}
      </button>
      <GraphSliderPlayOptions onChange={(next) => { onUpdate({ play: next }); }} play={play} symbol={parameter.symbol} /></div>
    <div className="graph-parameter-fields">{([
      ['value', 'Value'], ['minimum', 'Min'], ['maximum', 'Max'], ['step', 'Step'],
    ] as const).map(([key, label]) => <label key={key}><span>{label}</span><input
      aria-label={`${parameter.symbol} ${label.toLowerCase()}`} defaultValue={parameter[key] ?? ''}
      key={`${key}:${parameter[key] ?? ''}`} onBlur={(event) => commitNumber(key, event.currentTarget.value)}
      onKeyDown={(event) => { if (event.key === 'Enter') event.currentTarget.blur(); }}
      placeholder={key === 'step' ? 'none' : undefined} ref={key === 'value' ? valueFieldRef : undefined}
      step="any" type="number" /></label>)}</div>
  </div>;
}
