// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { ChartSpline, Info, MoveHorizontal, MoveVertical } from 'lucide-react';

import type { Settings } from '../../../types/calculator';
import type { GraphThreeControlsSetting } from '../../../lib/graphing/three-controls/setting';
import type { AxisUnits } from '../../../lib/graphing/axes/units';
import { AxisUnitButtons } from '../../graphing/AxisUnitButtons';
import { GraphControlsPanel } from './GraphControlsPanel';
import { GraphicsDiagnosticsPanel } from './GraphicsDiagnosticsPanel';

type GraphGpuRendering = Settings['graphGpuRendering'];

const GPU_OPTIONS: Array<{ value: GraphGpuRendering; label: string }> = [
  { value: 'auto', label: 'Auto' },
  { value: 'off', label: 'Off' },
];

/**
 * What the axes count in, the 3D controls, and graph rendering. GPU rendering is visual only: turning it off
 * returns every graph to the CPU renderer without changing mathematics.
 */
export function GraphingSettingsPanel({ axisUnits, gpuRendering, threeControls, onAxisUnitsChange, onGpuRenderingChange, onThreeControlsChange }: {
  axisUnits: AxisUnits;
  onAxisUnitsChange: (value: AxisUnits) => void;
  gpuRendering: GraphGpuRendering;
  threeControls: GraphThreeControlsSetting;
  onThreeControlsChange: (value: GraphThreeControlsSetting) => void;
  onGpuRenderingChange: (value: GraphGpuRendering) => void;
}) {
  return (
    <div className="graphing-settings">
      <section className="settings-page-card" data-testid="graph-axes-settings">
        <div className="settings-page-card-heading"><span>Graphing</span><h2>Axes</h2></div>
        <div className="settings-page-card-body">
          {([['x', MoveHorizontal], ['y', MoveVertical]] as const).map(([axis, Icon]) => (
            <div className="settings-page-row" key={axis}>
              <div className="settings-page-row-label"><Icon aria-hidden="true" size={17} /><span>Numbers on the {axis} axis</span></div>
              <div className="settings-page-row-control">
                <AxisUnitButtons axis={axis} className="settings-page-segmented" onChange={(unit) => onAxisUnitsChange({ ...axisUnits, [axis]: unit })} value={axisUnits[axis]} />
              </div>
            </div>
          ))}
          <p className="settings-page-note"><Info aria-hidden="true" size={14} /> For all your 2D graphs, and also under Grid &amp; Axes on a graph. Multiples
            of π suit curves such as sin x. A curve stays the same; only the numbers and the grid lines change.</p>
        </div>
      </section>
      <GraphControlsPanel onChange={onThreeControlsChange} setting={threeControls} />
      <section className="settings-page-card" data-testid="graphing-settings">
        <div className="settings-page-card-heading">
          <span>Graphing</span>
          <h2>Rendering</h2>
        </div>
        <div className="settings-page-card-body">
          <div className="settings-page-row">
            <div className="settings-page-row-label">
              <ChartSpline aria-hidden="true" size={17} />
              <span>GPU rendering</span>
              <small>Auto uses the GPU for supported graphs and falls back to standard rendering with a notice.</small>
            </div>
            <div className="settings-page-row-control">
              <div className="settings-page-segmented" role="group" aria-label="GPU rendering">
                {GPU_OPTIONS.map((option) => (
                  <button
                    key={option.value}
                    type="button"
                    aria-pressed={option.value === gpuRendering}
                    className={option.value === gpuRendering ? 'is-active' : ''}
                    onClick={() => onGpuRenderingChange(option.value)}
                  >
                    {option.label}
                  </button>
                ))}
              </div>
            </div>
          </div>
          <p className="settings-page-note">
            <Info aria-hidden="true" size={14} /> GPU pixels are display only. Trace, Analyze, and export always use the
            precise CPU evaluation.
          </p>
        </div>
      </section>
      <GraphicsDiagnosticsPanel />
    </div>
  );
}
