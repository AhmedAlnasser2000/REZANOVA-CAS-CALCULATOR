// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { checkNow } from '../../../lib/desktop-updates/desktop-updates';
import { useDesktopUpdates } from '../../../lib/desktop-updates/useDesktopUpdates';
import { useLanguage } from '../../../lib/language/language-context';
import type { Settings, SettingsPatch } from '../../../types/calculator';
import { SettingsRow, SettingsSection, ToggleRow } from './rows';

/** Settings → General → Updates (RELEASE4), in the desktop app only. A newer version is offered in the bar above. */
export function DesktopUpdatesPanel({ settings, onPatch }: {
  settings: Pick<Settings, 'checkForUpdates'>;
  onPatch: (patch: SettingsPatch) => void;
}) {
  const text = useLanguage().strings.shell.desktopUpdates;
  const { current, failure, phase, version } = useDesktopUpdates();
  const result = () => {
    if (phase === 'checking') return text.checking;
    if (phase === 'check-failed' && failure) return text.checkFailed[failure];
    if (phase === 'newest' && current) return text.newest(current);
    if (phase === 'installed' && version) return text.installed(version);
    if (version) return text.available(version, current ?? '');
    return text.notChecked;
  };
  return (
    <SettingsSection title={text.title} testId="settings-desktop-updates">
      <ToggleRow
        label={text.checkAtStart}
        hint={text.checkAtStartHint}
        checked={settings.checkForUpdates}
        onChange={checked => onPatch({ checkForUpdates: checked })}
      />
      <div aria-live="polite">
        <SettingsRow label={text.newestVersion} hint={result()}>
          <button
            type="button"
            className="settings-page-action"
            disabled={phase === 'checking' || phase === 'downloading' || phase === 'installed'}
            onClick={() => void checkNow()}
          >
            {text.checkNow}
          </button>
        </SettingsRow>
      </div>
    </SettingsSection>
  );
}
