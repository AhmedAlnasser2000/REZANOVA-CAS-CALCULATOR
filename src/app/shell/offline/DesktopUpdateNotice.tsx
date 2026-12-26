// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { useEffect, useRef } from 'react';
import {
  cancelDownload, checkAtStart, hideBar, openReleasesPage, restart, update,
} from '../../../lib/desktop-updates/desktop-updates';
import { useDesktopUpdates } from '../../../lib/desktop-updates/useDesktopUpdates';
import { useLanguage } from '../../../lib/language/language-context';
import { isTauriHost } from '../../../lib/pwa/offline-app';
import type { Settings, SettingsPatch } from '../../../types/calculator';
import { saveBeforeExit } from '../../runtime/tab-session-window';

type DesktopUpdateNoticeProps = {
  /** Null until the saved settings are loaded: only then is it known whether to check. */
  settings: Pick<Settings, 'checkForUpdates' | 'skippedUpdate'> | null;
  onPatch: (patch: SettingsPatch) => void;
};

/**
 * The desktop app's update bar (RELEASE4): "REZANOVA 0.5.0 is available", and what the click on Update then does. It
 * also asks once, at the start, whether there is a newer version. Nothing installs without a click.
 */
export function DesktopUpdateNotice({ settings, onPatch }: DesktopUpdateNoticeProps) {
  const text = useLanguage().strings.shell.desktopUpdates;
  const { bar, current, failure, installsItself, percent, phase, version } = useDesktopUpdates();
  const asked = useRef(false);

  useEffect(() => {
    // The switch says what the next start does; turning it on later asks nothing by itself.
    if (!settings || asked.current || !isTauriHost(window)) return;
    asked.current = true;
    if (settings.checkForUpdates) void checkAtStart(settings.skippedUpdate);
  }, [settings]);

  if (!bar || version === null) return null;
  const skip = () => {
    onPatch({ skippedUpdate: version });
    hideBar();
  };
  return (
    <div className="app-notice" data-testid="desktop-update-notice">
      {/* The percentage stands outside the status, so a screen reader does not read every step aloud. */}
      <span>
        <span role="status">
          {phase === 'available' ? text.available(version, current ?? '') : null}
          {phase === 'downloading' ? text.downloading(version) : null}
          {phase === 'install-failed' && failure ? text.installFailed[failure] : null}
          {phase === 'installed' ? text.installed(version) : null}
        </span>
        {phase === 'downloading' ? <progress aria-label={text.downloading(version)} max={100} value={percent} /> : null}
      </span>
      <span className="app-notice-actions">
        {phase === 'available' ? (
          <>
            <button type="button" className="is-main" onClick={() => void update()}>
              {installsItself ? text.update : text.openDownloadPage}
            </button>
            {installsItself ? <button type="button" onClick={() => void openReleasesPage()}>{text.whatsNew}</button> : null}
            <button type="button" onClick={skip}>{text.skip}</button>
            <button type="button" onClick={hideBar}>{text.later}</button>
          </>
        ) : null}
        {phase === 'downloading' ? <button type="button" onClick={() => void cancelDownload()}>{text.cancel}</button> : null}
        {phase === 'install-failed' ? (
          <>
            <button type="button" className="is-main" onClick={() => void openReleasesPage()}>{text.openDownloadPage}</button>
            <button type="button" onClick={() => void update()}>{text.tryAgain}</button>
            <button type="button" onClick={hideBar}>{text.later}</button>
          </>
        ) : null}
        {phase === 'installed' ? (
          <>
            <button type="button" className="is-main" onClick={() => void saveBeforeExit().then(restart)}>{text.restartNow}</button>
            <button type="button" onClick={hideBar}>{text.later}</button>
          </>
        ) : null}
      </span>
    </div>
  );
}
