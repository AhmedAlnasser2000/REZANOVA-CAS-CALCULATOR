// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { SettingsSwitch } from '../../../components/SettingsSwitch';
import { SettingsRow, SettingsSection } from './rows';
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
    return (
      <SettingsSection testId={`equation-settings-${level}s`} title={title}>
        {rules.map((rule) => (
          <SettingsRow key={rule.id} label={rule.title}>
            <SettingsSwitch
              checked={!hidden.has(rule.id)}
              label={`Show: ${rule.title}`}
              testId={`equation-rule-${rule.id}`}
              onChange={(shown) => set(rule.id, shown)}
            />
          </SettingsRow>
        ))}
      </SettingsSection>
    );
  };
  return (
    <>
      {card('warning', 'Warnings')}
      {card('hint', 'Hints')}
      <p className="settings-page-note">
        Errors always show: they stop Solve. A hidden rule still appears in the
        Problems panel&apos;s hidden list.
        {hiddenRules.length > 0 ? (
          <>
            {' '}
            <button type="button" className="settings-page-action" onClick={() => onHiddenRulesChange([])}>
              Show all
            </button>
          </>
        ) : null}
      </p>
    </>
  );
}
