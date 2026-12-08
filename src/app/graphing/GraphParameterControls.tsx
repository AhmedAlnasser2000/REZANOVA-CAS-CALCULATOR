import { Pause, Play } from 'lucide-react';
import { useEffect, useLayoutEffect, useRef, useState } from 'react';
import type { GraphItemSpecV1 } from '../../lib/graphing';
import { formatSliderValue, sliderGridDigits, snapSliderValue } from './motion/slider-grid';
import { useGraphMotion } from './motion/useGraphLiveLane';

type Parameter = Extract<GraphItemSpecV1, { kind: 'parameter' }>['parameter'];
/** `step: null` removes the step: the slider becomes continuous. */
type Values = Partial<Pick<Parameter, 'value' | 'minimum' | 'maximum' | 'animation'>> & { step?: number | null };

/** The readout's digits before the track has been measured. */
const UNMEASURED_DIGITS = 2;

export function GraphParameterControls({ item, onSettle, onUpdate, samplingBusy }: {
  item: Extract<GraphItemSpecV1, { kind: 'parameter' }>;
  onSettle: () => void;
  onUpdate: (values: Values) => boolean;
  samplingBusy: boolean;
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
  const digits = trackWidth >= 1 ? sliderGridDigits(parameter.minimum, parameter.maximum, trackWidth) : UNMEASURED_DIGITS;
  const grid = { minimum: parameter.minimum, maximum: parameter.maximum, digits, step: parameter.step };

  // While this slider moves, its knob and readout follow the live value; the saved value takes over at rest.
  const [liveValue, setLiveValue] = useState<number | null>(null);
  const movingRef = useRef(false);
  useEffect(() => motion?.subscribe((values) => {
    setLiveValue(values && parameter.symbol in values ? values[parameter.symbol]! : null);
  }), [motion, parameter.symbol]);
  const shown = liveValue ?? parameter.value;

  const move = (raw: number) => {
    const value = snapSliderValue(raw, grid);
    if (!motion) { onUpdate({ value }); return; }
    if (value === shown) return;
    movingRef.current = true;
    setLiveValue(value);
    motion.set(parameter.symbol, value);
  };
  /** The motion rests: the live value is committed. `always` also settles when nothing moved (Enter). */
  const rest = (always = false) => {
    if (motion && !movingRef.current && !always) return;
    movingRef.current = false;
    motion?.rest();
    onSettle();
  };

  const playing = parameter.animation?.enabled === true && !reducedMotion;
  // Play still advances on a fixed tick here; GRAPH-MOTION1's Play gate replaces it with the frame clock.
  const playStep = parameter.step ?? (parameter.maximum - parameter.minimum) / 60;
  useEffect(() => {
    if (!playing) return undefined;
    const timer = window.setInterval(() => {
      if (samplingBusy) return;
      const span = parameter.maximum - parameter.minimum;
      if (!(span > 0)) return;
      const candidate = parameter.value + playStep;
      onUpdate({ value: candidate > parameter.maximum ? parameter.minimum
        : snapSliderValue(candidate, { minimum: parameter.minimum, maximum: parameter.maximum, digits: 12 }) });
    }, 80);
    return () => window.clearInterval(timer);
  }, [onUpdate, parameter.maximum, parameter.minimum, parameter.value, playStep, playing, samplingBusy]);

  const commitNumber = (key: 'value' | 'minimum' | 'maximum' | 'step', rawValue: string) => {
    if (key === 'step' && rawValue.trim() === '') onUpdate({ step: null });
    else { const value = Number(rawValue); if (rawValue.trim() !== '' && Number.isFinite(value)) onUpdate({ [key]: value }); }
    onSettle();
  };
  return <div className="graph-parameter-controls" data-testid={`graph-parameter-${parameter.symbol}`}>
    <div className="graph-parameter-heading"><strong>{parameter.symbol}</strong>
      <span>{parameter.origin === 'authored-definition' ? 'Authored parameter' : 'Graph slider'}</span>
      <output aria-label={`${parameter.symbol} value`}>{formatSliderValue(shown, digits)}</output></div>
    <div className="graph-parameter-slider-row"><input aria-label={`${parameter.symbol} slider`}
      max={parameter.maximum} min={parameter.minimum} onBlur={() => { if (motion) rest(); }}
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
        className="graph-parameter-play" disabled={reducedMotion} onClick={() => {
          onUpdate({ animation: { direction: 'forward', enabled: !playing,
            periodMs: Math.max(80, Math.round((parameter.maximum - parameter.minimum) / playStep) * 80) } });
          if (playing) onSettle();
        }} title={reducedMotion ? 'Animation is disabled by reduced motion.' : undefined} type="button">
        {playing ? <Pause aria-hidden="true" size={14} /> : <Play aria-hidden="true" size={14} />}
      </button></div>
    <div className="graph-parameter-fields">{([
      ['value', 'Value'], ['minimum', 'Min'], ['maximum', 'Max'], ['step', 'Step'],
    ] as const).map(([key, label]) => <label key={key}><span>{label}</span><input
      aria-label={`${parameter.symbol} ${label.toLowerCase()}`} defaultValue={parameter[key] ?? ''}
      key={`${key}:${parameter[key] ?? ''}`} onBlur={(event) => commitNumber(key, event.currentTarget.value)}
      onKeyDown={(event) => { if (event.key === 'Enter') event.currentTarget.blur(); }}
      placeholder={key === 'step' ? 'none' : undefined} step="any" type="number" /></label>)}</div>
  </div>;
}
