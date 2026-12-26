// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { createPortal } from 'react-dom';
import { memo, useContext, useEffect, useLayoutEffect, useMemo, useRef, useState, type Dispatch, type RefObject, type SetStateAction } from 'react';
import { ChevronDown, Focus, Grid3X3, MoreHorizontal, PanelLeftClose, PanelLeftOpen, Redo2, Search, Undo2, X } from 'lucide-react';
import { useRaisedLayer } from '../../components/anchored-layer';
import { Dropdown } from '../../components/Dropdown';
import { useLightDismiss } from '../../components/useLightDismiss';
import { AxisUnitButtons } from './AxisUnitButtons';
import { GraphSpaceContext } from './graph-space-context';
import { GraphAxisUnitsContext } from './axis-units-context';
import { GraphThemeControls } from './GraphAppearanceControls';
import { GraphDomainMenu } from './GraphDomainMenu';
import { GraphViewNotice } from './GraphViewNotice';
import { graphViewNoticeText } from './graph-view-notice';
import { graphToolbarLevel, type GraphToolbarWidths } from './graph-toolbar-overflow';
import type { GraphAppearanceThemeV1, GraphComplexDisplayModeV1, GraphSpaceV1 } from '../../lib/graphing';
import type { useGraphWorkspaceController } from './useGraphWorkspaceController';

// The Graph toolbar (GRAPHING-UI1). As it narrows, controls leave the bar in
// this order: Theme, Accessible colors, 1:1 and Grid & Axes move into a "…"
// menu, Auto-Fit and Analyze show only their icons, and last the choice of how
// a complex map is drawn, Redo and Undo move too. Auto-Fit, Analyze, 2D/3D and
// the Real/Complex/Both switch always stay. What fits is worked out from a
// hidden row that always holds every control (graph-toolbar-overflow.ts),
// never from the bar itself.

const HIDE_ORDER = ['theme', 'colors', 'equal', 'grid', 'labels', 'display', 'redo', 'undo'] as const;
const DISPLAY_MODES = [{ value: 'domain-coloring', label: 'Domain color' }, { value: 'components', label: '2×2 components' }] as const;
type HideKey = typeof HIDE_ORDER[number];

type Controller = ReturnType<typeof useGraphWorkspaceController>;

/** An element's width with its horizontal margins. */
function outerWidth(element: HTMLElement) {
  const style = getComputedStyle(element);
  return element.getBoundingClientRect().width + (Number.parseFloat(style.marginLeft) || 0) + (Number.parseFloat(style.marginRight) || 0);
}

/**
 * On a phone the bar is one row: Real, Complex and Both are one button, which also holds how a map is drawn. On an
 * upright one the list is a sheet that is always there, so it has no button; on its side the bar stands in the title bar.
 */
export function GraphToolbar({ controller, equalAxes, gridPanelOpen, host = null, onToggleRail, phone = null, railCollapsed, setEqualAxes, setGridPanelOpen }: {
  controller: Controller;
  /** Where the bar is drawn instead of here. */
  host?: HTMLElement | null;
  phone?: 'upright' | 'sideways' | null;
  equalAxes: boolean;
  gridPanelOpen: boolean;
  /** The expression list's state and toggle (a drawer in narrow windows). */
  onToggleRail: () => void;
  railCollapsed: boolean;
  setEqualAxes: Dispatch<SetStateAction<boolean>>;
  setGridPanelOpen: Dispatch<SetStateAction<boolean>>;
}) {
  const { session } = controller; const { units: axisUnits, onChange: onAxisUnitsChange } = useContext(GraphAxisUnitsContext);
  const barRef = useRef<HTMLDivElement>(null);
  const { horizonLine, last: lastSpace, onChoose: onChooseSpace, onHorizonLine } = useContext(GraphSpaceContext);
  const measureRef = useRef<HTMLDivElement>(null);
  const moreButtonRef = useRef<HTMLButtonElement>(null);
  const moreMenuRef = useRef<HTMLDivElement>(null);
  const gridButtonRef = useRef<HTMLButtonElement>(null);
  const gridPanelRef = useRef<HTMLElement>(null);
  const [level, setLevel] = useState(0);
  const [moreOpen, setMoreOpen] = useState(false);
  const hidden = useMemo(() => new Set<HideKey>(HIDE_ORDER.slice(0, level)), [level]);

  useLayoutEffect(() => {
    const bar = barRef.current;
    const measure = measureRef.current;
    if (!bar || !measure) return undefined;
    const fit = () => {
      const available = bar.clientWidth;
      // Not laid out (a hidden tab, or a test DOM): nothing to fit yet.
      if (available === 0) return;
      const all = (key: string) => [...measure.querySelectorAll<HTMLElement>(`[data-measure="${key}"]`)];
      const width = (key: string) => all(key).reduce((sum, element) => sum + outerWidth(element), 0);
      const style = getComputedStyle(bar);
      const widths: GraphToolbarWidths = {
        fixed: all('fixed').map(outerWidth), history: all('history').map(outerWidth), theme: width('theme'), colors: width('colors'),
        equal: width('equal'), grid: width('grid'), autofit: width('autofit'), autofitIcon: width('autofit-icon'),
        analyze: width('analyze'), analyzeIcon: width('analyze-icon'), display: width('display'), more: width('more'),
        gap: Number.parseFloat(style.columnGap) || 0,
        padding: (Number.parseFloat(style.paddingLeft) || 0) + (Number.parseFloat(style.paddingRight) || 0),
      };
      setLevel(graphToolbarLevel(widths, available));
    };
    fit();
    if (typeof ResizeObserver === 'undefined') return undefined;
    // The bar's width comes from the workbench, the measuring row's from its content (theme name, view chip,
    // notice): neither depends on what the bar currently shows, so the level cannot feed back into itself.
    const observer = new ResizeObserver(fit);
    observer.observe(bar);
    observer.observe(measure);
    return () => observer.disconnect();
  }, [host]);

  const moreTriggers = useMemo(() => [moreButtonRef], []);
  const gridTriggers = useMemo(() => [gridButtonRef, moreButtonRef], []);
  useLightDismiss({ open: moreOpen, onClose: () => setMoreOpen(false), layerRef: moreMenuRef, triggerRefs: moreTriggers });
  useLightDismiss({ open: gridPanelOpen, onClose: () => setGridPanelOpen(false), layerRef: gridPanelRef, triggerRefs: gridTriggers });
  useRaisedLayer({ align: 'end', findButton: () => moreButtonRef.current, layerRef: moreMenuRef, onClose: () => setMoreOpen(false), open: moreOpen, sheet: true });
  // At the button that opened it, which is "…" while Grid & Axes is in that menu.
  useRaisedLayer({ findButton: () => gridButtonRef.current ?? moreButtonRef.current, layerRef: gridPanelRef, onClose: () => setGridPanelOpen(false), open: gridPanelOpen, sheet: true });
  // Opened from the "…" menu, its button has gone with the menu: the keyboard goes on in the panel.
  useEffect(() => { if (gridPanelOpen && !gridButtonRef.current) gridPanelRef.current?.focus({ preventScroll: true }); }, [gridPanelOpen]);

  const gridButton = (inMenu: boolean) => <button aria-expanded={gridPanelOpen} className="graph-toolbar-button"
    onClick={() => setGridPanelOpen((open) => !open)}
    ref={inMenu ? undefined : gridButtonRef} type="button">
    <Grid3X3 aria-hidden="true" size={17} /><span>Grid &amp; Axes</span>
  </button>;
  const { mode } = session.surface.viewPolicy; const dimension = mode === 'complex' ? '2d' : session.surface.panes.real.dimension;
  const space = dimension === '3d' ? session.surface.appearance.space ?? lastSpace : null;
  const themeControls = (inMenu: boolean) => <GraphThemeControls colorVisionMode={session.surface.appearance.colorVisionMode}
    onChange={(next) => { controller.updateAppearance(next); if (next.space) onChooseSpace?.(next.space); }} parts={inMenu
      ? { theme: hidden.has('theme'), colors: hidden.has('colors') }
      : { theme: !hidden.has('theme'), colors: !hidden.has('colors') }}
    space={space} theme={session.surface.appearance.theme} />;
  const equalButton = (inMenu: boolean) => <button aria-label="Equal axes" aria-pressed={equalAxes} className="graph-toolbar-button"
    onClick={() => setEqualAxes((current) => !current)}
    title="Equal axes: one unit is the same length on x and y, so circles are round" type="button">
    <span>{inMenu ? 'Equal axes (1:1)' : '1:1'}</span></button>;
  const { displayMode } = session.surface.complex;
  const displayChoice = () => <Dropdown aria-label="Complex map display" onChange={(next) => controller.updateComplexView({ displayMode: next })}
    options={DISPLAY_MODES} value={displayMode} />;
  const undoButton = <button aria-label="Undo graph edit" className="graph-toolbar-button graph-toolbar-button--icon"
      disabled={!controller.canUndo} onClick={controller.undo} type="button">
      <Undo2 aria-hidden="true" size={18} />
    </button>;
  const redoButton = <button aria-label="Redo graph edit" className="graph-toolbar-button graph-toolbar-button--icon"
      disabled={!controller.canRedo} onClick={controller.redo} type="button">
      <Redo2 aria-hidden="true" size={18} />
    </button>;
  const label = (text: string) => (hidden.has('labels') ? null : <span>{text}</span>);
  const bar = <div className="graph-toolbar" data-hidden-controls={level} ref={barRef} role="toolbar" aria-label="Graph controls">
      {phone === 'upright' ? null : <button
        aria-label={railCollapsed ? 'Expand expression rail' : 'Collapse expression rail'}
        className="graph-toolbar-button graph-toolbar-button--icon"
        onClick={onToggleRail}
        type="button"
      >
        {railCollapsed ? <PanelLeftOpen aria-hidden="true" size={18} /> : <PanelLeftClose aria-hidden="true" size={18} />}
      </button>}
      {hidden.has('undo') ? null : undoButton}
      {hidden.has('redo') ? null : redoButton}
      <button aria-label="Auto-Fit" className="graph-toolbar-button" onClick={controller.autoFit} title="Auto-Fit" type="button">
        <Focus aria-hidden="true" size={17} />
        {label('Auto-Fit')}
      </button>
      {hidden.has('grid') ? null : gridButton(false)}
      {hidden.has('theme') && hidden.has('colors') ? null : themeControls(false)}
      <button aria-label="Analyze" aria-pressed={session.surface.analyzeOpen} className="graph-toolbar-button" title="Analyze"
        onClick={() => {
          if (!session.surface.analyzeOpen && !session.surface.selectedItemId) {
            const first = session.document.items.find((item) => item.kind !== 'note' && item.kind !== 'parameter' && item.visible);
            if (first) controller.selectItem(first.itemId);
          }
          controller.updateAnalyze({ open: !session.surface.analyzeOpen });
        }} type="button"><Search aria-hidden="true" size={16} />{label('Analyze')}</button>
      <div aria-label="Graph dimension" className="graph-dimension-switch" role="group">
        {(['2d', '3d'] as const).map((value) => <button aria-pressed={dimension === value} disabled={mode === 'complex' && value === '3d'} key={value}
          onClick={() => { if (mode !== 'complex') controller.updatePaneView('real', { dimension: value }); }}
          title={mode === 'complex' ? 'Complex maps are drawn in 2D' : mode === 'both' ? `The Real graph in ${value.toUpperCase()}` : undefined}
          type="button">{value.toUpperCase()}</button>)}
      </div>
      {phone ? <GraphDomainMenu display={displayMode} displayModes={DISPLAY_MODES} domain={mode} onDisplay={(next) => controller.updateComplexView({ displayMode: next })}
        onDomain={controller.updateViewPolicy} /> : <div aria-label="Graph number domain" className="graph-domain-switch" role="group">
        {(['real', 'complex', 'both'] as const).map((one) => <button
          aria-pressed={mode === one} key={one}
          onClick={() => controller.updateViewPolicy(one)} type="button">
          {one[0].toUpperCase() + one.slice(1)}
        </button>)}
      </div>}
      {phone || mode === 'real' || hidden.has('display') ? null : displayChoice()}
      {hidden.has('equal') ? null : equalButton(false)}
      {level > 0 ? <div className="graph-toolbar-more">
        <button aria-expanded={moreOpen} aria-haspopup="true" aria-label="More graph controls"
          className="graph-toolbar-button graph-toolbar-button--icon" data-testid="graph-toolbar-more"
          onClick={() => setMoreOpen((open) => !open)} ref={moreButtonRef} type="button">
          <MoreHorizontal aria-hidden="true" size={18} />
        </button>
        {moreOpen ? <div aria-label="More graph controls" className="anchored-layer graph-toolbar-more-menu" data-testid="graph-toolbar-more-menu"
          ref={moreMenuRef} role="group">
          {hidden.has('redo') ? <div className="graph-toolbar-more-row">{hidden.has('undo') ? undoButton : null}{redoButton}</div> : null}
          {!phone && mode !== 'real' && hidden.has('display') ? <label className="graph-toolbar-more-choice"><span>Complex map</span>{displayChoice()}</label> : null}
          {hidden.has('grid') ? gridButton(true) : null}
          {hidden.has('theme') || hidden.has('colors') ? themeControls(true) : null}
          {hidden.has('equal') ? equalButton(true) : null}
        </div> : null}
      </div> : null}
      {phone === 'upright' ? null : <GraphViewNotice controller={controller} />}
    </div>;

  return <>
    {host ? createPortal(bar, host) : bar}

    {/* Every control at its natural width, never shown or reachable: what fits is worked out from these. */}
    <GraphToolbarMeasureRow measureRef={measureRef} display={mode === 'real' || phone ? null : displayMode} domain={mode}
      noticeText={phone === 'upright' ? null : graphViewNoticeText(controller)} phone={phone} space={space} theme={session.surface.appearance.theme} />

    {gridPanelOpen ? (
      <section aria-label="Grid and axes settings" className="anchored-layer graph-grid-panel" ref={gridPanelRef} tabIndex={-1}>
        <div className="graph-grid-panel-heading">
          <strong>Grid &amp; Axes</strong>
          <button aria-label="Close grid settings" onClick={() => {
            setGridPanelOpen(false);
            gridTriggers.map((ref) => ref.current).find((element) => element?.isConnected)?.focus();
          }} type="button">
            <X aria-hidden="true" size={15} />
          </button>
        </div>
        <span className="graph-grid-panel-label">Grid type</span>
        <div className="graph-grid-kind" role="group" aria-label="Grid type">
          {(['cartesian', 'polar', 'none'] as const).map((kind) => (
            <button
              aria-pressed={session.surface.grid.kind === kind}
              key={kind}
              onClick={() => controller.updateGrid({ kind, angleLabels: kind === 'polar' })}
              type="button"
            >
              {kind[0].toUpperCase() + kind.slice(1)}
            </button>
          ))}
        </div>
        {([
          ['major', 'Major grid'],
          ['minor', 'Minor grid'],
          ['axisNumbers', 'Axis numbers'],
          ['angleLabels', 'Angle values'],
          ['unitCircle', 'Unit Circle overlay'],
        ] as const).map(([key, label]) => (
          <label className="graph-grid-toggle" key={key}>
            <span>{label}</span>
            <input
              checked={session.surface.grid[key]}
              disabled={key === 'angleLabels' && session.surface.grid.kind !== 'polar'}
              onChange={(event) => controller.updateGrid({ [key]: event.currentTarget.checked })}
              type="checkbox"
            />
          </label>
        ))}
        {space && onHorizonLine ? <label className="graph-grid-toggle"><span>Horizon line</span>
          <input checked={horizonLine} onChange={(event) => onHorizonLine(event.currentTarget.checked)} type="checkbox" /></label> : null}
        {onAxisUnitsChange ? (['x', 'y'] as const).map((axis) => (
          <div className="graph-grid-toggle graph-grid-units" key={axis}>
            <span>{axis} axis</span>
            <AxisUnitButtons axis={axis} className="graph-grid-unit" disabled={session.surface.grid.kind !== 'cartesian'}
              onChange={(unit) => onAxisUnitsChange({ ...axisUnits, [axis]: unit })} short value={axisUnits[axis]} />
          </div>
        )) : null}
      </section>
    ) : null}
  </>;
}

/** The hidden measuring row; memoised so typing in the expression list never re-renders it. */
const GraphToolbarMeasureRow = memo(function GraphToolbarMeasureRow({ display, domain, measureRef, noticeText, phone, space, theme }: {
  /** How a complex map is drawn; null while none is shown. */
  display: GraphComplexDisplayModeV1 | null;
  domain: 'real' | 'complex' | 'both';
  measureRef: RefObject<HTMLDivElement | null>;
  noticeText: string | null;
  phone: 'upright' | 'sideways' | null;
  space: GraphSpaceV1 | null;
  theme: GraphAppearanceThemeV1;
}) {
  return <div aria-hidden="true" className="graph-toolbar-measure" inert ref={measureRef}>
      {phone === 'upright' ? null : <button className="graph-toolbar-button graph-toolbar-button--icon" data-measure="fixed" tabIndex={-1} type="button">
        <PanelLeftClose size={18} /></button>}
      <button className="graph-toolbar-button graph-toolbar-button--icon" data-measure="history" tabIndex={-1} type="button">
        <Undo2 size={18} /></button>
      <button className="graph-toolbar-button graph-toolbar-button--icon" data-measure="history" tabIndex={-1} type="button">
        <Redo2 size={18} /></button>
      <button className="graph-toolbar-button" data-measure="autofit" tabIndex={-1} type="button"><Focus size={17} /><span>Auto-Fit</span></button>
      <button className="graph-toolbar-button" data-measure="autofit-icon" tabIndex={-1} type="button"><Focus size={17} /></button>
      <button className="graph-toolbar-button" data-measure="grid" tabIndex={-1} type="button"><Grid3X3 size={17} /><span>Grid &amp; Axes</span></button>
      <div className="graph-toolbar-measure-item" data-measure="theme">
        <GraphThemeControls colorVisionMode="standard" onChange={() => {}} parts={{ theme: true, colors: false }}
          space={space} theme={theme} /></div>
      <div className="graph-toolbar-measure-item" data-measure="colors">
        <GraphThemeControls colorVisionMode="standard" onChange={() => {}} parts={{ theme: false, colors: true }}
          space={space} theme={theme} /></div>
      <button className="graph-toolbar-button" data-measure="analyze" tabIndex={-1} type="button"><Search size={16} /><span>Analyze</span></button>
      <button className="graph-toolbar-button" data-measure="analyze-icon" tabIndex={-1} type="button"><Search size={16} /></button>
      <div className="graph-dimension-switch" data-measure="fixed">
        {['2D', '3D'].map((value) => <button key={value} tabIndex={-1} type="button">{value}</button>)}</div>
      {phone ? <button className="dropdown graph-domain-menu-button" data-measure="fixed" tabIndex={-1} type="button"><span>{domain}</span><ChevronDown size={14} /></button>
        : <div className="graph-domain-switch" data-measure="fixed">
          {['Real', 'Complex', 'Both'].map((mode) => <button key={mode} tabIndex={-1} type="button">{mode}</button>)}</div>}
      {display ? <div className="graph-toolbar-measure-item" data-measure="display">
        <Dropdown aria-label="Complex map display" onChange={() => {}} options={DISPLAY_MODES} value={display} /></div> : null}
      <button className="graph-toolbar-button" data-measure="equal" tabIndex={-1} type="button"><span>1:1</span></button>
      <button className="graph-toolbar-button graph-toolbar-button--icon" data-measure="more" tabIndex={-1} type="button">
        <MoreHorizontal size={18} /></button>
      {noticeText !== null
        ? <span className="graph-view-notice" data-measure="fixed">{noticeText}<button tabIndex={-1} type="button">Undo</button></span>
        : null}
    </div>;
});
