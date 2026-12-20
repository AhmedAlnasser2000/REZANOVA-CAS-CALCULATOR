// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import {
  useCallback,
  useEffect,
  useMemo,
  useRef,
  useState,
  type FormEvent,
  type KeyboardEvent as ReactKeyboardEvent,
  type MouseEvent,
} from 'react';
import {
  BookOpen,
  Calculator,
  NotebookTabs,
  History,
  LineChart,
  Menu,
  MoreHorizontal,
  Plus,
  Settings,
  X,
  type LucideIcon,
} from 'lucide-react';
import {
  OPEN_WORKSPACE_CREATE_MENU_EVENT,
  isWorkspaceCreateMenuShortcut,
} from './workspaceCreateMenu';
import { useLanguage } from '../../lib/language/language-context';
import { promptInstall } from '../../lib/pwa/offline-app';
import { openSupportPage } from '../../lib/support/support-link';
import { useOfflineApp } from '../../lib/pwa/useOfflineApp';
import { InstallStepsDialog } from './offline/InstallStepsDialog';
import type {
  WorkspaceInstanceId,
  WorkspaceKind,
} from '../runtime/workspace-instances';
import type {
  WorkspaceSurfaceKind,
  WorkspaceTabActionPolicy,
} from '../runtime/workspace-surfaces';
import {
  GRAPHING_PAGE_WORKSPACE_KIND,
  GUIDE_PAGE_WORKSPACE_KIND,
  HISTORY_PAGE_WORKSPACE_KIND,
  NOTEBOOK_PAGE_WORKSPACE_KIND,
  SETTINGS_PAGE_WORKSPACE_KIND,
  type SingletonAppPageWorkspaceKind,
} from '../runtime/app-page-workspaces';
import { DEFAULT_LAUNCHER_CATEGORIES } from '../../types/calculator';
import {
  isLauncherEntryAvailable,
  UNAVAILABLE_WORKSPACE_SIGN,
} from '../../lib/workspaces/availability';

/** Retired workspaces stay listed in the create menu, disabled and signed, so pages show what is being rebuilt. */
const UNAVAILABLE_LAUNCHER_ENTRIES = DEFAULT_LAUNCHER_CATEGORIES
  .flatMap((category) => category.entries)
  .filter((entry) => !isLauncherEntryAvailable(entry));

export type WorkspaceTabItem = {
  id: WorkspaceInstanceId;
  title: string;
  workspaceKind: WorkspaceKind;
  surfaceKind: WorkspaceSurfaceKind;
  actionPolicy: WorkspaceTabActionPolicy;
  compartmentLabel: string;
  isActive: boolean;
  activeJobCount: number;
};

type WorkspaceTabsProps = {
  tabs: readonly WorkspaceTabItem[];
  onCloseOtherTabs: (tabId: WorkspaceInstanceId) => void;
  onCloseTab: (tabId: WorkspaceInstanceId) => void;
  onCreateBlankTab: () => void;
  onCreateGraphPageTab: () => void;
  onCreateNotebookPageTab: () => void;
  onFocusTab: (tabId: WorkspaceInstanceId) => void;
  onOpenAppPageTab: (workspaceKind: SingletonAppPageWorkspaceKind) => void;
  onOpenNewIntegration?: () => void;
  onRenameTab: (tabId: WorkspaceInstanceId, title: string) => void;
  onStopJobsInTab: (tabId: WorkspaceInstanceId) => void;
};

type ConfirmAction =
  | {
      kind: 'close';
      tab: WorkspaceTabItem;
    }
  | {
      kind: 'close-others';
      tab: WorkspaceTabItem;
      affectedCount: number;
    };

function isBusy(tab: WorkspaceTabItem) {
  return tab.activeJobCount > 0;
}

function workspaceTabIcon(tab: WorkspaceTabItem): LucideIcon {
  if (tab.workspaceKind === SETTINGS_PAGE_WORKSPACE_KIND) {
    return Settings;
  }
  if (tab.workspaceKind === HISTORY_PAGE_WORKSPACE_KIND) {
    return History;
  }
  if (tab.workspaceKind === GUIDE_PAGE_WORKSPACE_KIND) {
    return BookOpen;
  }
  if (tab.workspaceKind === NOTEBOOK_PAGE_WORKSPACE_KIND) {
    return NotebookTabs;
  }
  if (tab.workspaceKind === GRAPHING_PAGE_WORKSPACE_KIND) {
    return LineChart;
  }

  return Calculator;
}

/** The Menu's entries a keyboard can reach. */
function enabledMenuItems(menu: HTMLElement | null) {
  return Array.from(
    menu?.querySelectorAll<HTMLButtonElement>('[role="menuitem"]:not([disabled]):not([aria-disabled="true"])') ?? [],
  );
}

export function WorkspaceTabs({
  onCloseOtherTabs,
  onCloseTab,
  onCreateBlankTab,
  onCreateGraphPageTab,
  onCreateNotebookPageTab,
  onFocusTab,
  onOpenAppPageTab,
  onOpenNewIntegration,
  onRenameTab,
  onStopJobsInTab,
  tabs,
}: WorkspaceTabsProps) {
  const { strings } = useLanguage();
  const tabText = strings.shell.workspaceTabs;
  const [openMenuTabId, setOpenMenuTabId] = useState<WorkspaceInstanceId | null>(null);
  const [createMenuOpen, setCreateMenuOpen] = useState(false);
  const [renamingTabId, setRenamingTabId] = useState<WorkspaceInstanceId | null>(null);
  const [renameDraft, setRenameDraft] = useState('');
  const [confirmAction, setConfirmAction] = useState<ConfirmAction | null>(null);
  const [installStepsOpen, setInstallStepsOpen] = useState(false);
  const { install } = useOfflineApp();

  const createMenuRef = useRef<HTMLDivElement | null>(null);
  const tabListRef = useRef<HTMLDivElement | null>(null);
  const activeTabId = tabs.find((tab) => tab.isActive)?.id ?? null;

  // The open tab is never hidden (OFFLINE1 phone pass): when it changes, the strip scrolls it into view, clear of the
  // + and Menu buttons pinned at its right end. Only the strip scrolls, never the page.
  useEffect(() => {
    const list = tabListRef.current;
    const tab = list?.querySelector<HTMLElement>('.workspace-tab.is-active');
    if (!list || !tab) return;
    const pinned = Array.from(list.querySelectorAll<HTMLElement>('.workspace-tab-add, .workspace-tab-add-menu'))
      .reduce((sum, button) => sum + button.offsetWidth + 6, 0);
    const left = tab.offsetLeft; const right = left + tab.offsetWidth;
    if (left < list.scrollLeft) list.scrollLeft = Math.max(0, left - 4);
    else if (right > list.scrollLeft + list.clientWidth - pinned) list.scrollLeft = right - list.clientWidth + pinned + 4;
  }, [activeTabId, tabs.length]);
  const createMenuButtonRef = useRef<HTMLButtonElement | null>(null);
  const focusCreateMenuOnOpenRef = useRef(false);

  // Ctrl+K (Cmd+K on macOS) opens the Menu from anywhere; the capture phase lets it win inside a focused math field.
  // Other surfaces ask for it with requestWorkspaceCreateMenu() (G1 STRIP1, 2026-12-04).
  useEffect(() => {
    function openCreateMenu() {
      setOpenMenuTabId(null);
      focusCreateMenuOnOpenRef.current = true;
      setCreateMenuOpen(true);
    }
    function handleShortcut(event: KeyboardEvent) {
      if (event.defaultPrevented || event.repeat || !isWorkspaceCreateMenuShortcut(event)) {
        return;
      }
      event.preventDefault();
      event.stopPropagation();
      openCreateMenu();
    }
    window.addEventListener('keydown', handleShortcut, true);
    window.addEventListener(OPEN_WORKSPACE_CREATE_MENU_EVENT, openCreateMenu);
    return () => {
      window.removeEventListener('keydown', handleShortcut, true);
      window.removeEventListener(OPEN_WORKSPACE_CREATE_MENU_EVENT, openCreateMenu);
    };
  }, []);

  // The open Menu is the topmost thing: Escape closes it and nothing else, and focus returns to its button.
  useEffect(() => {
    if (!createMenuOpen) {
      return undefined;
    }
    function handleEscape(event: KeyboardEvent) {
      if (event.key !== 'Escape') {
        return;
      }
      event.preventDefault();
      event.stopPropagation();
      setCreateMenuOpen(false);
      createMenuButtonRef.current?.focus();
    }
    window.addEventListener('keydown', handleEscape, true);
    return () => window.removeEventListener('keydown', handleEscape, true);
  }, [createMenuOpen]);

  useEffect(() => {
    if (!createMenuOpen || !focusCreateMenuOnOpenRef.current) {
      return;
    }
    focusCreateMenuOnOpenRef.current = false;
    enabledMenuItems(createMenuRef.current)[0]?.focus();
  }, [createMenuOpen]);

  /** The Menu's own arrows: Up and Down move between its entries, Home and End jump; Enter activates the button. */
  function moveCreateMenuFocus(event: ReactKeyboardEvent<HTMLDivElement>) {
    const items = enabledMenuItems(createMenuRef.current);
    if (items.length === 0) {
      return;
    }
    const current = items.indexOf(document.activeElement as HTMLButtonElement);
    const next = event.key === 'ArrowDown'
      ? (current + 1) % items.length
      : event.key === 'ArrowUp'
        ? (current <= 0 ? items.length - 1 : current - 1)
        : event.key === 'Home'
          ? 0
          : event.key === 'End'
            ? items.length - 1
            : null;
    if (next === null) {
      return;
    }
    event.preventDefault();
    items[next]?.focus();
  }

  const openMenuTab = useMemo(
    () => tabs.find((tab) => tab.id === openMenuTabId) ?? null,
    [openMenuTabId, tabs],
  );

  function stopEvent(event: MouseEvent<HTMLElement>) {
    event.stopPropagation();
  }

  function beginRename(tab: WorkspaceTabItem) {
    if (!tab.actionPolicy.canRename) {
      setOpenMenuTabId(null);
      return;
    }
    setRenameDraft(tab.title);
    setRenamingTabId(tab.id);
    setOpenMenuTabId(null);
  }

  function createBlankTabFromMenu() {
    setCreateMenuOpen(false);
    onCreateBlankTab();
  }

  function openAppPageFromMenu(workspaceKind: SingletonAppPageWorkspaceKind) {
    setCreateMenuOpen(false);
    onOpenAppPageTab(workspaceKind);
  }

  function createNotebookFromMenu() {
    setCreateMenuOpen(false);
    onCreateNotebookPageTab();
  }

  function createGraphFromMenu() {
    setCreateMenuOpen(false);
    onCreateGraphPageTab();
  }

  // Install as app (OFFLINE1 decision 5): the browser's own prompt, or Safari's steps where there is none.
  function installAppFromMenu() {
    setCreateMenuOpen(false);
    if (install === 'prompt') void promptInstall();
    else if (install === 'safari-steps') setInstallStepsOpen(true);
  }

  // Support REZANOVA (SPONSOR1): the Patreon page, in a browser tab or the system browser.
  function openSupportFromMenu() {
    setCreateMenuOpen(false);
    void openSupportPage();
  }

  const closeInstallSteps = useCallback(() => {
    setInstallStepsOpen(false);
    createMenuButtonRef.current?.focus();
  }, []);

  function openNewIntegrationFromMenu() {
    setCreateMenuOpen(false);
    onOpenNewIntegration?.();
  }

  function submitRename(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!renamingTabId) {
      return;
    }
    onRenameTab(renamingTabId, renameDraft);
    setRenamingTabId(null);
    setRenameDraft('');
  }

  function requestClose(tab: WorkspaceTabItem) {
    setOpenMenuTabId(null);
    if (isBusy(tab)) {
      setConfirmAction({ kind: 'close', tab });
      return;
    }
    onCloseTab(tab.id);
  }

  function requestCloseOthers(tab: WorkspaceTabItem) {
    setOpenMenuTabId(null);
    const affectedCount = tabs.filter((candidate) => candidate.id !== tab.id && isBusy(candidate)).length;
    if (affectedCount > 0) {
      setConfirmAction({ kind: 'close-others', tab, affectedCount });
      return;
    }
    onCloseOtherTabs(tab.id);
  }

  function confirmClose() {
    if (!confirmAction) {
      return;
    }
    if (confirmAction.kind === 'close') {
      onCloseTab(confirmAction.tab.id);
    } else {
      onCloseOtherTabs(confirmAction.tab.id);
    }
    setConfirmAction(null);
  }

  function cancelClose() {
    setConfirmAction(null);
  }

  return (
    <section className="workspace-tabs-shell" aria-label={tabText.workspaceTabs}>
      <div className="workspace-tabs-list" role="tablist" aria-label={tabText.openWorkspaces} ref={tabListRef}>
        {tabs.map((tab) => {
          const tabIsBusy = isBusy(tab);
          const isRenaming = renamingTabId === tab.id;
          const TabIcon = workspaceTabIcon(tab);

          return (
            <div
              key={tab.id}
              className={`workspace-tab ${tab.isActive ? 'is-active' : ''} ${tabIsBusy ? 'is-busy' : ''}`}
              data-testid="workspace-tab"
              data-surface-kind={tab.surfaceKind}
              data-workspace-kind={tab.workspaceKind}
              onContextMenu={(event) => {
                event.preventDefault();
                setOpenMenuTabId(tab.id);
              }}
            >
              {isRenaming ? (
                <form className="workspace-tab-rename" onSubmit={submitRename}>
                  <input
                    aria-label={tabText.workspaceTabName}
                    autoFocus
                    value={renameDraft}
                    onChange={(event) => setRenameDraft(event.target.value)}
                    onClick={stopEvent}
                  />
                  <button type="submit">{tabText.save}</button>
                  <button
                    type="button"
                    onClick={(event) => {
                      stopEvent(event);
                      setRenamingTabId(null);
                    }}
                  >
                    {tabText.cancel}
                  </button>
                </form>
              ) : (
                <>
                  <button
                    type="button"
                    className="workspace-tab-main"
                    role="tab"
                    aria-selected={tab.isActive}
                    onClick={() => onFocusTab(tab.id)}
                  >
                    <TabIcon aria-hidden="true" size={17} />
                    <span>
                      <span className="workspace-tab-title">{tab.title}</span>
                      <span className="workspace-tab-meta">
                        {tab.compartmentLabel}
                        {tabIsBusy ? ` · ${tabText.runningMeta}` : ''}
                      </span>
                    </span>
                  </button>
                  <button
                    type="button"
                    className="workspace-tab-menu-button"
                    aria-label={tabText.openActionsFor(tab.title)}
                    data-testid="workspace-tab-menu-button"
                    onClick={(event) => {
                      stopEvent(event);
                      setCreateMenuOpen(false);
                      setOpenMenuTabId((currentId) => currentId === tab.id ? null : tab.id);
                    }}
                  >
                    <MoreHorizontal aria-hidden="true" size={17} />
                  </button>
                  <button
                    type="button"
                    className="workspace-tab-close"
                    aria-label={tabText.closeTab(tab.title)}
                    onClick={(event) => {
                      stopEvent(event);
                      requestClose(tab);
                    }}
                  >
                    <X aria-hidden="true" size={16} />
                  </button>
                </>
              )}
            </div>
          );
        })}
        <button
          type="button"
          className="workspace-tab-add"
          aria-label={tabText.newEquationTab}
          data-testid="workspace-tab-add"
          onClick={() => {
            setCreateMenuOpen(false);
            onCreateBlankTab();
          }}
        >
          <Plus aria-hidden="true" size={19} />
        </button>
        <button
          type="button"
          ref={createMenuButtonRef}
          className="workspace-tab-add-menu"
          aria-label={tabText.openCreateMenu}
          aria-expanded={createMenuOpen}
          data-testid="workspace-tab-add-menu"
          onClick={() => {
            setOpenMenuTabId(null);
            setCreateMenuOpen((currentValue) => !currentValue);
          }}
        >
          {/* The app's Menu: three lines, so it is not mistaken for the open tab's own "…" beside it (OFFLINE1 decision 20, F). */}
          <Menu aria-hidden="true" size={18} />
        </button>
      </div>

      {createMenuOpen ? (
        <div
          ref={createMenuRef}
          className="workspace-tab-menu workspace-tab-create-menu"
          role="menu"
          data-testid="workspace-tab-create-menu"
          onKeyDown={moveCreateMenuFocus}
        >
          <strong>{tabText.createMenuTitle}</strong>
          <button type="button" role="menuitem" onClick={createBlankTabFromMenu}>
            {tabText.newEquationTab}
          </button>
          <button type="button" role="menuitem" onClick={createGraphFromMenu}>
            {tabText.newGraphPage}
          </button>
          <button
            type="button"
            role="menuitem"
            onClick={() => openAppPageFromMenu(GUIDE_PAGE_WORKSPACE_KIND)}
          >
            {tabText.openGuidePage}
          </button>
          <button type="button" role="menuitem" onClick={createNotebookFromMenu}>
            {tabText.newNotebookPage}
          </button>
          <button
            type="button"
            role="menuitem"
            onClick={() => openAppPageFromMenu(SETTINGS_PAGE_WORKSPACE_KIND)}
          >
            {tabText.openSettingsPage}
          </button>
          <button
            type="button"
            role="menuitem"
            onClick={() => openAppPageFromMenu(HISTORY_PAGE_WORKSPACE_KIND)}
          >
            {tabText.openHistoryPage}
          </button>
          {onOpenNewIntegration ? (
            <button type="button" role="menuitem" onClick={openNewIntegrationFromMenu}>
              {tabText.openNewIntegrationPage}
            </button>
          ) : null}
          {install ? (
            <button
              type="button"
              role="menuitem"
              onClick={installAppFromMenu}
              data-testid="workspace-tab-install-app"
            >
              {tabText.installApp}
            </button>
          ) : null}
          <button type="button" role="menuitem" onClick={openSupportFromMenu}>
            {tabText.supportApp}
          </button>
          {UNAVAILABLE_LAUNCHER_ENTRIES.length > 0 ? (
            <div
              className="workspace-tab-menu-group"
              role="group"
              aria-label={tabText.beingRebuiltTitle}
              data-testid="workspace-tab-unavailable-group"
            >
              <strong>{tabText.beingRebuiltTitle}</strong>
              {UNAVAILABLE_LAUNCHER_ENTRIES.map((entry) => (
                <button
                  key={entry.id}
                  type="button"
                  role="menuitem"
                  disabled
                  aria-disabled="true"
                  title={UNAVAILABLE_WORKSPACE_SIGN}
                  data-unavailable="true"
                >
                  <span>{entry.label}</span>
                  <span className="workspace-tab-menu-sign">{UNAVAILABLE_WORKSPACE_SIGN}</span>
                </button>
              ))}
            </div>
          ) : null}
        </div>
      ) : null}

      {openMenuTab ? (
        <div className="workspace-tab-menu" role="menu" data-testid="workspace-tab-menu">
          <strong>{openMenuTab.title}</strong>
          {openMenuTab.actionPolicy.canRename ? (
            <button type="button" role="menuitem" onClick={() => beginRename(openMenuTab)}>
              {tabText.rename}
            </button>
          ) : null}
          <button type="button" role="menuitem" onClick={() => requestClose(openMenuTab)}>
            {tabText.close}
          </button>
          <button type="button" role="menuitem" onClick={() => requestCloseOthers(openMenuTab)}>
            {tabText.closeOthers}
          </button>
          {openMenuTab.actionPolicy.canStopJobs ? (
            <button
              type="button"
              role="menuitem"
              disabled={!isBusy(openMenuTab)}
              onClick={() => {
                setOpenMenuTabId(null);
                onStopJobsInTab(openMenuTab.id);
              }}
            >
              {tabText.stopJobsInThisTab}
            </button>
          ) : null}
        </div>
      ) : null}

      {confirmAction ? (
        <div
          className="workspace-tab-confirm"
          role="alertdialog"
          aria-label={tabText.closeWithActiveJobs}
        >
          <strong>
            {confirmAction.kind === 'close'
              ? tabText.closeTabPrompt(confirmAction.tab.title)
              : tabText.closeOtherTabsAround(confirmAction.tab.title)}
          </strong>
          <p>
            {confirmAction.kind === 'close'
              ? tabText.activeWorkCloseMessage
              : tabText.otherTabsActiveWorkCloseMessage(confirmAction.affectedCount)}
          </p>
          <div className="workspace-tab-confirm-actions">
            <button type="button" onClick={confirmClose}>
              {tabText.cancelJobsAndClose}
            </button>
            <button type="button" onClick={cancelClose}>
              {tabText.keepOpen}
            </button>
          </div>
        </div>
      ) : null}
      {installStepsOpen ? <InstallStepsDialog onClose={closeInstallSteps} /> : null}
    </section>
  );
}
