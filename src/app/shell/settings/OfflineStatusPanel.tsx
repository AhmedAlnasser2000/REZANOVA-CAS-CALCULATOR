// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { CheckCircle2, CircleDashed, ShieldAlert, ShieldCheck, ShieldQuestion, type LucideIcon } from 'lucide-react';
import { useEffect, useState } from 'react';
import { useLanguage } from '../../../lib/language/language-context';
import { cachedVersion, dataProtected, isTauriHost } from '../../../lib/pwa/offline-app';
import { useOfflineApp } from '../../../lib/pwa/useOfflineApp';

function StatusRow({ icon: Icon, text, detail, testId }: {
  icon: LucideIcon;
  text: string;
  detail?: string | null;
  testId: string;
}) {
  return (
    <div className="settings-page-status-row" data-testid={testId}>
      <Icon aria-hidden="true" size={18} />
      <span>{text}</span>
      {detail ? <small>{detail}</small> : null}
    </div>
  );
}

/**
 * Settings → General → Offline (OFFLINE1 decision 7): whether this version is saved for offline use, which version,
 * and whether the browser keeps the app's data when disk space runs low. The desktop app is always offline.
 */
export function OfflineStatusPanel() {
  const { strings } = useLanguage();
  const text = strings.shell.offline;
  const { supported, offlineReady } = useOfflineApp();
  const [version, setVersion] = useState<string | null>(null);
  const [protectedData, setProtectedData] = useState<boolean | null>(null);
  const desktop = isTauriHost(window);

  useEffect(() => {
    if (desktop || !supported) return;
    let live = true;
    void cachedVersion().then(next => live && setVersion(next));
    void dataProtected().then(next => live && setProtectedData(next));
    return () => {
      live = false;
    };
  }, [desktop, supported, offlineReady]);

  if (desktop) {
    return (
      <div className="settings-page-status-stack">
        <StatusRow icon={CheckCircle2} text={text.desktopOffline} testId="offline-status-ready" />
      </div>
    );
  }
  if (!supported) {
    return (
      <div className="settings-page-status-stack">
        <StatusRow icon={CircleDashed} text={text.notSupported} testId="offline-status-ready" />
      </div>
    );
  }
  const dataRow =
    protectedData === true
      ? { icon: ShieldCheck, text: text.dataProtected }
      : protectedData === false
        ? { icon: ShieldAlert, text: text.dataNotProtected }
        : { icon: ShieldQuestion, text: text.dataUnknown };
  return (
    <div className="settings-page-status-stack">
      <StatusRow
        icon={offlineReady ? CheckCircle2 : CircleDashed}
        text={offlineReady ? text.readyOffline : text.notReadyOffline}
        detail={offlineReady && version ? text.version(version) : null}
        testId="offline-status-ready"
      />
      <StatusRow icon={dataRow.icon} text={dataRow.text} testId="offline-status-data" />
    </div>
  );
}
