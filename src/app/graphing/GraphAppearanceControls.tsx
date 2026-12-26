// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { type CSSProperties, type RefObject, useEffect, useMemo, useRef } from 'react';
import { graphSpaceBackdrop } from './graph-space-context';
import { useLightDismiss } from '../../components/useLightDismiss';
import { Dropdown } from '../../components/Dropdown';
import { useRaisedLayer } from '../../components/anchored-layer';
import {
  GRAPH_COLOR_TOKENS,
  GRAPH_SPACE_NAMES,
  graphThemeLabel,
  normalizeGraphItemPresentation,
  resolveGraphPresentationColor,
  type GraphAppearanceThemeV1,
  type GraphItemPresentation,
  type GraphItemPresentationV2,
  type GraphSpaceV1,
} from '../../lib/graphing';

const THEMES = (['technical', 'paper', 'aurora', 'luminous'] as const).map((value) => ({ value, label: graphThemeLabel(value) }));
const WIDTHS = [{ value: 'thin', label: 'Thin' }, { value: 'normal', label: 'Normal' }, { value: 'strong', label: 'Strong' }] as const;
const LINES = [{ value: 'solid', label: 'Solid' }, { value: 'dashed', label: 'Dashed' }, { value: 'dotted', label: 'Dotted' }] as const;
const LABELS = [{ value: 'auto', label: 'Auto' }, { value: 'always', label: 'Always' }, { value: 'never', label: 'Never' }] as const;

export function GraphThemeControls({
  colorVisionMode,
  onChange,
  parts = { theme: true, colors: true },
  space,
  theme,
}: {
  colorVisionMode: 'standard' | 'color-vision-friendly';
  onChange: (value: {
    theme?: GraphAppearanceThemeV1;
    space?: GraphSpaceV1;
    colorVisionMode?: 'standard' | 'color-vision-friendly';
  }) => void;
  /** Which of the two controls to show (the toolbar moves each into its overflow menu separately). */
  parts?: { theme: boolean; colors: boolean };
  /** The space of a graph shown in 3D: the list then holds the spaces in place of the backgrounds. */
  space: GraphSpaceV1 | null;
  theme: GraphAppearanceThemeV1;
}) {
  return <div className="graph-theme-controls">
    {parts.theme ? <label>
      <span>Theme</span>
      {space ? <Dropdown aria-label="Graph theme" onChange={(next) => onChange({ space: next })} options={GRAPH_SPACE_NAMES} value={space} />
        : <Dropdown aria-label="Graph theme" onChange={(next) => onChange({ theme: next })} options={THEMES} value={theme} />}
    </label> : null}
    {parts.colors ? <button aria-pressed={colorVisionMode === 'color-vision-friendly'}
      onClick={() => onChange({ colorVisionMode: colorVisionMode === 'standard'
        ? 'color-vision-friendly' : 'standard' })} type="button">
      Accessible colors
    </button> : null}
  </div>;
}

function luminance(hex: string) {
  const channels = [1, 3, 5].map((start) => Number.parseInt(hex.slice(start, start + 2), 16) / 255)
    .map((value) => value <= 0.03928 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4);
  return channels[0]! * 0.2126 + channels[1]! * 0.7152 + channels[2]! * 0.0722;
}

function hasLowContrast(color: string, theme: GraphAppearanceThemeV1, space: GraphSpaceV1 | null | undefined) {
  const background = space ? graphSpaceBackdrop(space) : theme === 'paper' ? '#f4f0e6' : theme === 'aurora' ? '#0a1722' : '#081416';
  const foreground = luminance(color);
  const backdrop = luminance(background);
  return (Math.max(foreground, backdrop) + 0.05) / (Math.min(foreground, backdrop) + 0.05) < 2.4;
}

export function GraphStylePopover({
  colorVisionMode,
  onClose,
  onReset,
  onUpdate,
  presentation,
  space,
  theme,
  title = 'Curve style',
  triggerRef,
}: {
  colorVisionMode: 'standard' | 'color-vision-friendly';
  onClose: () => void;
  /** A piecewise branch's style can return to its default colour. */
  onReset?: () => void;
  title?: string;
  /** The row's colour swatch: pressing it toggles the popover, and focus returns to it on Escape or Close. */
  triggerRef: RefObject<HTMLButtonElement | null>;
  onUpdate: (presentation: GraphItemPresentationV2) => void;
  presentation: GraphItemPresentation;
  space?: GraphSpaceV1 | null | undefined;
  theme: GraphAppearanceThemeV1;
}) {
  const panelRef = useRef<HTMLDivElement | null>(null);
  const triggerRefs = useMemo(() => [triggerRef], [triggerRef]);
  useLightDismiss({ open: true, onClose, layerRef: panelRef, triggerRefs });
  useRaisedLayer({ beside: true, onClose, layerRef: panelRef, findButton: () => triggerRef.current, sheet: true });
  const value = normalizeGraphItemPresentation(presentation);
  const resolvedColor = resolveGraphPresentationColor(value, colorVisionMode);
  useEffect(() => {
    panelRef.current?.focus({ preventScroll: true });
  }, []);
  const patch = (next: Partial<GraphItemPresentationV2>) => onUpdate({ ...value, ...next });
  return <div aria-label={title} className="anchored-layer graph-style-popover" ref={panelRef} role="dialog" tabIndex={-1}>
    <div className="graph-style-heading"><strong>{title}</strong>
      {onReset ? <button onClick={onReset} type="button">Default</button> : null}
      <button aria-label={`Close ${title.toLowerCase()}`} onClick={() => { onClose(); triggerRef.current?.focus(); }} type="button">Close</button></div>
    <div aria-label="Curve palette" className="graph-style-palette" role="group">
      {GRAPH_COLOR_TOKENS.map((token) => {
        const candidate: GraphItemPresentationV2 = { ...value, color: { kind: 'token', token } };
        const color = resolveGraphPresentationColor(candidate, colorVisionMode);
        return <button aria-label={`Use ${token.replace('graph-', '')}`} aria-pressed={
          value.color.kind === 'token' && value.color.token === token
        } className="graph-style-swatch" key={token} onClick={() => patch({
          color: { kind: 'token', token },
        })} style={{ '--graph-swatch': color } as CSSProperties} type="button" />;
      })}
    </div>
    <label className="graph-style-field"><span>Custom color</span>
      <input aria-label="Custom curve color" onChange={(event) => patch({
        color: { kind: 'custom', value: event.currentTarget.value },
      })} type="color" value={resolvedColor} /></label>
    {hasLowContrast(resolvedColor, theme, space) ? <p className="graph-style-warning" role="status">
      This color may be difficult to see on the current canvas.
    </p> : null}
    <div className="graph-style-grid">
      <label><span>Width</span><Dropdown aria-label="Curve width" onChange={(strokeWidth) => patch({ strokeWidth })} options={WIDTHS} value={value.strokeWidth} /></label>
      <label><span>Line</span><Dropdown aria-label="Curve line style" onChange={(stroke) => patch({ stroke })} options={LINES} value={value.stroke} /></label>
    </div>
    <label className="graph-style-range"><span>Curve opacity</span><output>{Math.round(value.strokeOpacity * 100)}%</output>
      <input aria-label="Curve opacity" max="1" min="0.15" onChange={(event) => patch({
        strokeOpacity: event.currentTarget.valueAsNumber,
      })} step="0.05" type="range" value={value.strokeOpacity} /></label>
    <label className="graph-style-range"><span>Region opacity</span><output>{Math.round(value.regionOpacity * 100)}%</output>
      <input aria-label="Region opacity" max="0.8" min="0" onChange={(event) => patch({
        regionOpacity: event.currentTarget.valueAsNumber,
      })} step="0.05" type="range" value={value.regionOpacity} /></label>
    <label className="graph-style-toggle"><span>Soft halo</span><input checked={value.halo === 'soft'}
      onChange={(event) => patch({ halo: event.currentTarget.checked ? 'soft' : 'none' })} type="checkbox" /></label>
    <label className="graph-style-toggle"><span>Semantic markers</span><input checked={value.markers === 'semantic'}
      onChange={(event) => patch({ markers: event.currentTarget.checked ? 'semantic' : 'none' })} type="checkbox" /></label>
    <label className="graph-style-field"><span>Labels</span><Dropdown aria-label="Curve labels" onChange={(label) => patch({ label })} options={LABELS} value={value.label} /></label>
  </div>;
}
