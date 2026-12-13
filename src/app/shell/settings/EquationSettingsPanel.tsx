// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { Info, TriangleAlert, Lightbulb } from 'lucide-react';

import { SettingsSwitch } from '../../../components/SettingsSwitch';
import { HIDEABLE_RULES, type HideableRule } from '../../../lib/input-language/rules';

/**
 * The Equation page's warning and hint rules (W0B-1 WIRING1 part 1b; user decisions 2026-12-05 and 2026-12-06): a
 * switch per rule, on while the rule shows in the Problems panel. Errors are never hidden: they stop Solve.
 */
export function EquationSettingsPanel({ hiddenRules, onHiddenRulesChange }: {
  hiddenRules: readonly string[];
  onHiddenRulesChange: (hiddenRules: string[]) => void;
}) {
  const hidden = new Set(hiddenRules);
  const set = (id: string, shown: boolean) => onHiddenRulesChange(shown
    ? hiddenRules.filter((h) => h !== id)
    : HIDEABLE_RULES.map((r) => r.id).filter((r) => r === id || hidden.has(r)));
  const card = (level: HideableRule['level'], title: string) => {
    const rules = HIDEABLE_RULES.filter((r) => r.level === level);
    const Icon = level === 'warning' ? TriangleAlert : Lightbulb;
    return (
      <section className="settings-page-card" data-testid={`equation-settings-${level}s`}>
        <div className="settings-page-card-heading">
          <span>Equation</span>
          <h2>{title}</h2>
        </div>
        <div className="settings-page-card-body">
          {rules.map((rule) => (
            <div className="settings-page-row" key={rule.id}>
              <div className="settings-page-row-label">
                <Icon aria-hidden="true" size={17} />
                <span>{rule.title}</span>
              </div>
              <div className="settings-page-row-control">
                <SettingsSwitch
                  checked={!hidden.has(rule.id)}
                  label={`Show: ${rule.title}`}
                  testId={`equation-rule-${rule.id}`}
                  onChange={(shown) => set(rule.id, shown)}
                />
              </div>
            </div>
          ))}
        </div>
      </section>
    );
  };
  return (
    <>
      {card('warning', 'Warnings')}
      {card('hint', 'Hints')}
      <p className="settings-page-note">
        <Info aria-hidden="true" size={14} /> Errors always show: they stop Solve. A hidden rule still appears in the
        Problems panel&apos;s hidden list.
        {hiddenRules.length > 0 ? (
          <>
            {' '}
            <button type="button" className="settings-page-secondary-action" onClick={() => onHiddenRulesChange([])}>
              Show all
            </button>
          </>
        ) : null}
      </p>
    </>
  );
}
