// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { AxisUnit } from '../../lib/graphing/axes/units';

const UNITS: readonly { unit: AxisUnit; name: string; short: string }[] = [
  { unit: 'plain', name: 'Plain numbers', short: 'Plain' }, { unit: 'pi', name: 'Multiples of π', short: 'π' },
];

/** Plain numbers or multiples of π for one axis, the same pair in Settings and in Grid & Axes. */
export function AxisUnitButtons({ axis, className, disabled = false, onChange, short = false, value }: {
  axis: 'x' | 'y'; className: string; disabled?: boolean; onChange: (unit: AxisUnit) => void; short?: boolean; value: AxisUnit;
}) {
  return (
    <div aria-label={`Numbers on the ${axis} axis`} className={className} role="group">
      {UNITS.map(({ unit, name, short: shortName }) => (
        <button aria-label={name} aria-pressed={unit === value} className={unit === value ? 'is-active' : ''} disabled={disabled}
          key={unit} onClick={() => onChange(unit)} type="button">{short ? shortName : name}</button>
      ))}
    </div>
  );
}
