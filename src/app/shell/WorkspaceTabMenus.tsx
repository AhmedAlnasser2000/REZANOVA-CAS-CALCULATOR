// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { useState } from 'react';
import { ChevronDown, ChevronRight, Clock, Download, Heart, Pencil, Square, X } from 'lucide-react';
import { AnchoredMenu } from '../../components/AnchoredMenu';
import { MathStatic } from '../../components/MathStatic';
import { useLanguage } from '../../lib/language/language-context';
import brandMark from '../../../src-tauri/icons/32x32.png';
import { promptInstall } from '../../lib/pwa/offline-app';
import { useOfflineApp } from '../../lib/pwa/useOfflineApp';
import { openSupportPage } from '../../lib/support/support-link';
import { isLauncherEntryAvailable, UNAVAILABLE_WORKSPACE_SIGN } from '../../lib/workspaces/availability';
import { DEFAULT_LAUNCHER_CATEGORIES } from '../../types/calculator';
import {
  appPageWorkspaceTitle, GRAPHING_PAGE_WORKSPACE_KIND, GUIDE_PAGE_WORKSPACE_KIND, HISTORY_PAGE_WORKSPACE_KIND,
  NEW_EQUATION_PAGE_WORKSPACE_KIND, NEW_INTEGRATION_PAGE_WORKSPACE_KIND, NOTEBOOK_PAGE_WORKSPACE_KIND, SETTINGS_PAGE_WORKSPACE_KIND,
  type SingletonAppPageWorkspaceKind,
} from '../runtime/app-page-workspaces';
import type { WorkspaceTabActionPolicy } from '../runtime/workspace-surfaces';
import { WorkspaceIcon } from './WorkspaceIcon';
import type { ClosedTabItem } from './WorkspaceTabs';

/** Retired workspaces stay listed, disabled and signed, so people see what is being rebuilt. */
const BEING_REBUILT = DEFAULT_LAUNCHER_CATEGORIES.flatMap((category) => category.entries).filter((entry) => !isLauncherEntryAvailable(entry));
const APP_PAGES = [GUIDE_PAGE_WORKSPACE_KIND, HISTORY_PAGE_WORKSPACE_KIND, SETTINGS_PAGE_WORKSPACE_KIND] as const;

export type OpenedAt = { button: HTMLElement; fromKeyboard?: boolean };
type MenuProps = OpenedAt & { onClose: () => void };

/** The "+" list: the workspaces a new tab can be, and the tabs closed last. */
export function NewTabMenu({ button, closedTabs, fromKeyboard, onClose, onEquation, onGraphing, onIntegration, onNotebook, onReopenTab }: MenuProps & {
  closedTabs: readonly ClosedTabItem[];
  onReopenTab: (tabId: ClosedTabItem['id']) => void;
  onEquation: () => void;
  onGraphing: () => void;
  onIntegration?: () => void;
  onNotebook: () => void;
}) {
  const text = useLanguage().strings.shell.workspaceTabs;
  const kinds = [
    [NEW_EQUATION_PAGE_WORKSPACE_KIND, onEquation], [GRAPHING_PAGE_WORKSPACE_KIND, onGraphing],
    [NEW_INTEGRATION_PAGE_WORKSPACE_KIND, onIntegration], [NOTEBOOK_PAGE_WORKSPACE_KIND, onNotebook],
  ] as const;
  return <AnchoredMenu button={button} fromKeyboard={fromKeyboard} label={text.newTab} onClose={onClose} testId="workspace-tab-create-menu">
    {kinds.map(([kind, open]) => (open ? <button key={kind} onClick={() => { onClose(); open(); }} role="menuitem" type="button">
      <WorkspaceIcon kind={kind} /><span>{appPageWorkspaceTitle(kind)}</span>
    </button> : null))}
    {closedTabs.length > 0 ? <>
      <hr />
      <div aria-label={text.recentlyClosed} className="closed-tabs" data-testid="closed-tabs" role="group">
        <p aria-hidden="true">{text.recentlyClosed}</p>
        {closedTabs.map(({ formula, id, title, workspaceKind }) => <button key={id} onClick={() => { onClose(); onReopenTab(id); }} role="menuitem" type="button">
          <WorkspaceIcon kind={workspaceKind} /><span>{title}</span>
          {formula ? <span aria-hidden="true" className="closed-tab-formula"><MathStatic latex={formula} normalizeDisplay={false} /></span> : null}
        </button>)}
      </div>
    </> : null}
  </AnchoredMenu>;
}

/** The app's own menu, behind the three lines. */
export function AppMenu({ button, fromKeyboard, onClose, onInstallSteps, onOpenAppPageTab }: MenuProps & {
  onInstallSteps: () => void;
  onOpenAppPageTab: (kind: SingletonAppPageWorkspaceKind) => void;
}) {
  const text = useLanguage().strings.shell.workspaceTabs; const { install } = useOfflineApp(); const [rebuilt, setRebuilt] = useState(false);
  const Arrow = rebuilt ? ChevronDown : ChevronRight;
  return <AnchoredMenu button={button} fromKeyboard={fromKeyboard} label={text.appMenu} onClose={onClose} testId="workspace-tab-app-menu">
    {/* The app's mark, where a phone's pages have no bottom line to show it. */}
    <div aria-hidden="true" className="app-menu-brand"><img alt="" src={brandMark} /><strong>REZANOVA</strong></div>
    {APP_PAGES.map((kind) => <button key={kind} onClick={() => { onClose(); onOpenAppPageTab(kind); }} role="menuitem" type="button">
      <WorkspaceIcon kind={kind} /><span>{appPageWorkspaceTitle(kind)}</span>
    </button>)}
    <hr />
    {/* The browser's own prompt, or Safari's steps where there is none (OFFLINE1 decision 5). */}
    {install ? <button data-testid="workspace-tab-install-app" onClick={() => { onClose(); if (install === 'prompt') void promptInstall(); else onInstallSteps(); }} role="menuitem" type="button">
      <Download aria-hidden="true" size={16} /><span>{text.installApp}</span>
    </button> : null}
    {/* The Patreon page, in a browser tab or the system browser (SPONSOR1). */}
    <button onClick={() => { onClose(); void openSupportPage(); }} role="menuitem" type="button"><Heart aria-hidden="true" size={16} /><span>{text.supportApp}</span></button>
    {BEING_REBUILT.length > 0 ? <>
      <hr />
      <button aria-expanded={rebuilt} onClick={() => setRebuilt(!rebuilt)} role="menuitem" type="button">
        <Clock aria-hidden="true" size={16} /><span>{text.beingRebuilt(BEING_REBUILT.length)}</span><Arrow aria-hidden="true" className="anchored-menu-arrow" size={15} />
      </button>
      {rebuilt ? <div aria-label={text.beingRebuiltTitle} data-testid="workspace-tab-unavailable-group" role="group">
        {BEING_REBUILT.map((entry) => <button aria-disabled="true" aria-label={`${entry.label}. ${UNAVAILABLE_WORKSPACE_SIGN}`} data-unavailable="true" disabled key={entry.id} role="menuitem" type="button">
          <span>{entry.label}</span>
        </button>)}
      </div> : null}
    </> : null}
  </AnchoredMenu>;
}

/** What the "…" of a tab offers. */
export function TabMenu({ busy, button, fromKeyboard, onClose, onCloseOthers, onCloseTab, onRename, onStop, policy, title }: MenuProps & {
  busy: boolean;
  onCloseOthers: () => void;
  onCloseTab: () => void;
  onRename: () => void;
  onStop: () => void;
  policy: WorkspaceTabActionPolicy;
  title: string;
}) {
  const text = useLanguage().strings.shell.workspaceTabs; const choose = (act: () => void) => () => { onClose(); act(); };
  return <AnchoredMenu button={button} fromKeyboard={fromKeyboard} label={text.openActionsFor(title)} onClose={onClose} testId="workspace-tab-menu">
    {policy.canRename ? <><button onClick={choose(onRename)} role="menuitem" type="button"><Pencil aria-hidden="true" size={15} /><span>{text.rename}</span></button><hr /></> : null}
    <button onClick={choose(onCloseTab)} role="menuitem" type="button"><X aria-hidden="true" size={15} /><span>{text.close}</span></button>
    <button onClick={choose(onCloseOthers)} role="menuitem" type="button"><i /><span>{text.closeOthers}</span></button>
    {policy.canStopJobs ? <button disabled={!busy} onClick={choose(onStop)} role="menuitem" type="button"><Square aria-hidden="true" size={15} /><span>{text.stopJobsInThisTab}</span></button> : null}
  </AnchoredMenu>;
}
