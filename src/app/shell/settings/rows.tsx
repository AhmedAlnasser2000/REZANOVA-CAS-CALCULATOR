// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { ReactNode } from 'react';
import { SettingsSwitch } from '../../../components/SettingsSwitch';

/** A heading and the rows under it. */
export function SettingsSection({ children, testId, title }: { children: ReactNode; testId?: string; title: string }) {
  return (
    <section className="settings-page-card" data-testid={testId}>
      <h3>{title}</h3>
      {children}
    </section>
  );
}

/** One setting: its name at the left with a line about it, and its control at the right. */
export function SettingsRow({ children, hint, label, testId }: { children: ReactNode; hint?: string; label: string; testId?: string }) {
  return (
    <div className="settings-page-row">
      <div className="settings-page-row-label">
        <span>{label}</span>
        {hint ? <small>{hint}</small> : null}
      </div>
      <div className="settings-page-row-control" data-testid={testId}>{children}</div>
    </div>
  );
}

/** A few words of which one is chosen. */
export function SegmentedControl<T extends string | number>({ getLabel, label, onChange, options, value }: {
  getLabel: (option: T) => string;
  label?: string;
  onChange: (option: T) => void;
  options: readonly T[];
  value: T;
}) {
  return (
    <div aria-label={label} className="settings-page-segmented" role={label ? 'group' : undefined}>
      {options.map((option) => (
        <button
          key={option}
          type="button"
          aria-pressed={option === value}
          className={option === value ? 'is-active' : ''}
          onClick={() => onChange(option)}
        >
          {getLabel(option)}
        </button>
      ))}
    </div>
  );
}

export function ToggleRow({ checked, hint, label, onChange }: { checked: boolean; hint?: string; label: string; onChange: (checked: boolean) => void }) {
  return <SettingsRow hint={hint} label={label}><SettingsSwitch checked={checked} label={label} onChange={onChange} /></SettingsRow>;
}

/** A number with − and + buttons, all three named after the setting they change (`label`). */
export function NumberStepper({ label, max, min, onChange, value }: { label: string; max?: number; min: number; onChange: (value: number) => void; value: number }) {
  const decrement = Math.max(min, value - 1);
  const increment = typeof max === 'number' ? Math.min(max, value + 1) : value + 1;
  return (
    <div className="settings-page-stepper">
      <button type="button" aria-label={`Decrease ${label}`} onClick={() => onChange(decrement)}>−</button>
      <input
        aria-label={label}
        type="number"
        min={min}
        max={max}
        value={value}
        onChange={(event) => onChange(Number(event.currentTarget.value))}
      />
      <button type="button" aria-label={`Increase ${label}`} onClick={() => onChange(increment)}>+</button>
    </div>
  );
}
