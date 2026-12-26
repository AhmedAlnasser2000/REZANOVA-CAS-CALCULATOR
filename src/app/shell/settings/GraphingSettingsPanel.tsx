// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { Settings } from '../../../types/calculator';
import type { GraphThreeControlsSetting } from '../../../lib/graphing/three-controls/setting';
import type { AxisUnits } from '../../../lib/graphing/axes/units';
import { AxisUnitButtons } from '../../graphing/AxisUnitButtons';
import { GraphControlsPanel } from './GraphControlsPanel';
import { GraphicsDiagnosticsPanel } from './GraphicsDiagnosticsPanel';
import { SegmentedControl, SettingsRow, SettingsSection, ToggleRow } from './rows';

type GraphGpuRendering = Settings['graphGpuRendering'];

/**
 * What the axes count in, the horizon of 3D graphs, their controls, and graph rendering. GPU rendering is visual only: turning it off
 * returns every graph to the CPU renderer without changing mathematics.
 */
export function GraphingSettingsPanel({
  axisUnits, gpuRendering, horizonLine, threeControls, onAxisUnitsChange, onGpuRenderingChange, onHorizonLineChange, onThreeControlsChange,
}: {
  axisUnits: AxisUnits;
  onAxisUnitsChange: (value: AxisUnits) => void;
  gpuRendering: GraphGpuRendering;
  horizonLine: boolean;
  onHorizonLineChange: (shown: boolean) => void;
  threeControls: GraphThreeControlsSetting;
  onThreeControlsChange: (value: GraphThreeControlsSetting) => void;
  onGpuRenderingChange: (value: GraphGpuRendering) => void;
}) {
  return (
    <div className="graphing-settings">
      <SettingsSection testId="graph-axes-settings" title="Axes">
        {(['x', 'y'] as const).map((axis) => (
          <SettingsRow key={axis} label={`Numbers on the ${axis} axis`}>
            <AxisUnitButtons axis={axis} className="settings-page-segmented" onChange={(unit) => onAxisUnitsChange({ ...axisUnits, [axis]: unit })} value={axisUnits[axis]} />
          </SettingsRow>
        ))}
        <p className="settings-page-note">For all your 2D graphs, and also under Grid &amp; Axes on a graph. Multiples
          of π suit curves such as sin x. A curve stays the same; only the numbers and the grid lines change.</p>
      </SettingsSection>
      <SettingsSection testId="graph-space-settings" title="3D spaces">
        <ToggleRow checked={horizonLine} hint="A narrow lighter line where the ground ends, in every 3D graph. Also under Grid &amp; Axes on a 3D graph."
          label="Light line at the horizon" onChange={onHorizonLineChange} />
      </SettingsSection>
      <GraphControlsPanel onChange={onThreeControlsChange} setting={threeControls} />
      <SettingsSection testId="graphing-settings" title="Rendering">
        <SettingsRow hint="Auto uses the GPU for supported graphs and falls back to standard rendering with a notice." label="GPU rendering">
          <SegmentedControl
            getLabel={(option) => (option === 'auto' ? 'Auto' : 'Off')}
            label="GPU rendering"
            onChange={onGpuRenderingChange}
            options={['auto', 'off']}
            value={gpuRendering}
          />
        </SettingsRow>
        <p className="settings-page-note">
          GPU pixels are display only. Trace, Analyze, and export always use the precise CPU evaluation.
        </p>
      </SettingsSection>
      <GraphicsDiagnosticsPanel />
    </div>
  );
}
