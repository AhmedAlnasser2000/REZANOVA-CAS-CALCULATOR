// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { useEffect, useRef } from 'react';
import { useLanguage } from '../../../lib/language/language-context';
import { installStepsKind } from '../../../lib/pwa/offline-app';

/**
 * Safari has no install prompt, so Menu → Install as app shows Safari's own steps instead (OFFLINE1 decision 5):
 * Share → Add to Home Screen on iPhone and iPad, File → Add to Dock on a Mac. Escape or Close dismisses it.
 */
export function InstallStepsDialog({ onClose }: { onClose: () => void }) {
  const { strings } = useLanguage();
  const text = strings.shell.offline;
  const closeRef = useRef<HTMLButtonElement | null>(null);

  useEffect(() => {
    closeRef.current?.focus();
    function closeOnEscape(event: KeyboardEvent) {
      if (event.key !== 'Escape') return;
      event.preventDefault();
      onClose();
    }
    window.addEventListener('keydown', closeOnEscape);
    return () => window.removeEventListener('keydown', closeOnEscape);
  }, [onClose]);

  return (
    <div className="install-steps-layer">
      <div
        className="install-steps-dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby="install-steps-title"
        data-testid="install-steps-dialog"
      >
        <strong id="install-steps-title">{text.installStepsTitle}</strong>
        <p>{installStepsKind() === 'apple-mobile' ? text.installStepsAppleMobile : text.installStepsMac}</p>
        <p className="install-steps-note">{text.installStepsNote}</p>
        <div className="install-steps-actions">
          <button ref={closeRef} type="button" onClick={onClose}>
            {text.close}
          </button>
        </div>
      </div>
    </div>
  );
}
