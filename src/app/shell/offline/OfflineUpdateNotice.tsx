// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { useLanguage } from '../../../lib/language/language-context';
import { activateUpdate } from '../../../lib/pwa/offline-app';
import { useOfflineApp } from '../../../lib/pwa/useOfflineApp';

/**
 * "A new version of REZANOVA is ready. Reload" (OFFLINE1 decision 4). The page reloads only when Reload is clicked;
 * if the notice is ignored, the new version starts the next time the app is opened.
 */
export function OfflineUpdateNotice() {
  const { strings } = useLanguage();
  const { updateReady } = useOfflineApp();
  if (!updateReady) return null;
  const text = strings.shell.offline;
  return (
    <div className="app-notice" role="status" data-testid="offline-update-notice">
      <span>{text.updateReady}</span>
      <button type="button" onClick={activateUpdate}>
        {text.reload}
      </button>
    </div>
  );
}
