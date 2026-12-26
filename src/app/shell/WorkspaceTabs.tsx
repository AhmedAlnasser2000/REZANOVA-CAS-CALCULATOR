// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { useCallback, useEffect, useRef, useState, type FormEvent, type KeyboardEvent as ReactKeyboardEvent, type MouseEvent } from 'react';
import { Menu, MoreHorizontal, Plus, X } from 'lucide-react';
import { AnchoredMenu } from '../../components/AnchoredMenu';
import { usePhoneLayout } from '../../lib/device/phone-layout';
import { useLanguage } from '../../lib/language/language-context';
import { watchKeyboardRoom } from '../../lib/virtual-keyboard/keyboard-room';
import { GRAPHING_PAGE_WORKSPACE_KIND, type SingletonAppPageWorkspaceKind } from '../runtime/app-page-workspaces';
import type { WorkspaceInstanceId, WorkspaceKind } from '../runtime/workspace-instances';
import type { WorkspaceSurfaceKind, WorkspaceTabActionPolicy } from '../runtime/workspace-surfaces';
import { ClosedTabNote } from './ClosedTabNote';
import { InstallStepsDialog } from './offline/InstallStepsDialog';
import { isWorkspaceCreateMenuShortcut, OPEN_WORKSPACE_CREATE_MENU_EVENT } from './workspaceCreateMenu';
import { WorkspaceIcon } from './WorkspaceIcon';
import { OpenTabsMenu, WorkspacePhoneBar } from './WorkspacePhoneBar';
import { useClosedNoteEnd, type ClosedNote } from './useClosedNoteEnd';
import { useRestingTab } from './useRestingTab';
import { WorkspaceTabCard } from './WorkspaceTabCard';
import { AppMenu, NewTabMenu, TabMenu, type OpenedAt } from './WorkspaceTabMenus';

export type WorkspaceTabItem = {
  id: WorkspaceInstanceId;
  title: string;
  workspaceKind: WorkspaceKind;
  surfaceKind: WorkspaceSurfaceKind;
  actionPolicy: WorkspaceTabActionPolicy;
  isActive: boolean;
  activeJobCount: number;
};

/** A tab the "+" list can bring back. */
export type ClosedTabItem = { id: WorkspaceInstanceId; title: string; workspaceKind: WorkspaceKind; formula: string | null };

type WorkspaceTabsProps = {
  tabs: readonly WorkspaceTabItem[];
  /** The last tabs closed with work in them, the newest first. */
  closedTabs?: readonly ClosedTabItem[];
  /** What the last closing took, while its note offers Undo. */
  closedNote?: ClosedNote | null;
  onDismissClosedNote?: () => void;
  onReopenTab?: (tabId: WorkspaceInstanceId) => void;
  onUndoClose?: () => void;
  /** What a tab's card shows; `null` for a page without formulas. */
  formulasOf?: (tabId: WorkspaceInstanceId) => readonly string[] | null;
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

/** One thing is open at a time: the "+" list, the app's menu, a phone's list of tabs, a tab's menu, or the question before closing. */
type Opened = OpenedAt & (
  | { what: 'new' | 'app' | 'tabs' }
  | { what: 'tab' | 'close' | 'close-others'; tabId: WorkspaceInstanceId }
);

const NO_CLOSED_TABS: readonly ClosedTabItem[] = []; const nothing = () => undefined;
const isBusy = (tab: WorkspaceTabItem) => tab.activeJobCount > 0;
/** Whether closing the tab would lose a calculation. A graph only draws, and draws again when it comes back. */
const wouldLoseJob = (tab: WorkspaceTabItem) => isBusy(tab) && tab.workspaceKind !== GRAPHING_PAGE_WORKSPACE_KIND;

/** "Graphing 2": the name shortens before its number does. */
function TabTitle({ title }: { title: string }) {
  const [, name, number] = /^(.*\S)\s(\d+)$/su.exec(title) ?? ['', title, ''];
  return <span className="workspace-tab-title"><span>{name}</span>{number ? <>{' '}<span>{number}</span></> : null}</span>;
}

/** The slim strip along the window's top edge (APP-FRAME1): the open tabs, "+" and the app's menu. */
export function WorkspaceTabs({
  closedNote = null, closedTabs = NO_CLOSED_TABS, onDismissClosedNote = nothing, onReopenTab = nothing, onUndoClose = nothing,
  formulasOf, onCloseOtherTabs, onCloseTab, onCreateBlankTab, onCreateGraphPageTab, onCreateNotebookPageTab, onFocusTab, onOpenAppPageTab,
  onOpenNewIntegration, onRenameTab, onStopJobsInTab, tabs,
}: WorkspaceTabsProps) {
  const text = useLanguage().strings.shell.workspaceTabs;
  const [opened, setOpened] = useState<Opened | null>(null);
  const [renaming, setRenaming] = useState<{ id: WorkspaceInstanceId; draft: string } | null>(null);
  const [installStepsOpen, setInstallStepsOpen] = useState(false);
  const listRef = useRef<HTMLDivElement | null>(null);
  const addRef = useRef<HTMLButtonElement | null>(null); const appMenuRef = useRef<HTMLButtonElement | null>(null);
  const { leave: hideCard, resting, watch } = useRestingTab();
  const holdNote = useClosedNoteEnd(closedNote, opened?.what === 'tabs', onDismissClosedNote);
  const phone = usePhoneLayout() !== null; const titleRef = useRef<HTMLButtonElement | null>(null);
  useEffect(() => (phone ? watchKeyboardRoom() : undefined), [phone]);
  const activeTabId = tabs.find((tab) => tab.isActive)?.id ?? null;
  const close = useCallback(() => setOpened(null), []);

  // The open tab is never hidden (OFFLINE1 phone pass): when it changes, the strip scrolls it into view, clear of the
  // "+" and menu buttons pinned at its right end. Only the strip scrolls, never the page.
  useEffect(() => {
    const list = listRef.current; if (!list) return undefined;
    const show = () => {
      const tab = list.querySelector<HTMLElement>('.workspace-tab.is-active'); if (!tab) return;
      const pinned = list.querySelector<HTMLElement>('.workspace-tabs-end')?.offsetWidth ?? 0;
      const left = tab.offsetLeft; const right = left + tab.offsetWidth;
      if (left < list.scrollLeft) list.scrollLeft = Math.max(0, left - 4);
      else if (right > list.scrollLeft + list.clientWidth - pinned) list.scrollLeft = right - list.clientWidth + pinned + 4;
    };
    show(); // and again when the window gets narrower
    const watch = typeof ResizeObserver === 'undefined' ? null : new ResizeObserver(show); watch?.observe(list);
    return () => watch?.disconnect();
  }, [activeTabId, phone, tabs.length]);

  /** The arrow keys, Home and End walk along the tabs; Enter opens the one they stand on. */
  const walkTabs = (event: ReactKeyboardEvent<HTMLElement>) => {
    const all = [...event.currentTarget.querySelectorAll<HTMLElement>('[role="tab"]')]; const at = all.indexOf(event.target as HTMLElement); if (at < 0) return;
    const next = event.key === 'ArrowRight' ? (at + 1) % all.length : event.key === 'ArrowLeft' ? (at + all.length - 1) % all.length : event.key === 'Home' ? 0 : event.key === 'End' ? all.length - 1 : -1;
    if (next < 0) return;
    event.preventDefault(); all[next]!.focus();
  };

  // Ctrl+K (Cmd+K on macOS) opens the "+" list from anywhere; the capture phase lets it win inside a focused math field.
  // Other surfaces ask for it with requestWorkspaceCreateMenu() (G1 STRIP1, 2026-12-04).
  useEffect(() => {
    const open = () => { if (addRef.current) setOpened({ what: 'new', button: addRef.current, fromKeyboard: true }); };
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.defaultPrevented || event.repeat || !isWorkspaceCreateMenuShortcut(event)) return;
      event.preventDefault(); event.stopPropagation(); open();
    };
    window.addEventListener('keydown', onKeyDown, true); window.addEventListener(OPEN_WORKSPACE_CREATE_MENU_EVENT, open);
    return () => { window.removeEventListener('keydown', onKeyDown, true); window.removeEventListener(OPEN_WORKSPACE_CREATE_MENU_EVENT, open); };
  }, []);

  /** Opens a strip button's menu, or closes it when it is the open one. A click made with the keyboard has no `detail`. */
  const toggle = (what: 'new' | 'app') => (event: MouseEvent<HTMLButtonElement>) =>
    setOpened(opened?.what === what ? null : { what, button: event.currentTarget, fromKeyboard: event.detail === 0 });
  const tabElement = (id: WorkspaceInstanceId) => titleRef.current ?? [...(listRef.current?.children ?? [])].find((element): element is HTMLElement => element instanceof HTMLElement && element.dataset.tabId === id);
  // The field of a name gives the focus back to the tab it named.
  const named = useRef<WorkspaceInstanceId | null>(null);
  useEffect(() => { if (renaming || named.current === null) return; const tab = tabElement(named.current); named.current = null; (tab?.querySelector<HTMLElement>('[role="tab"]') ?? tab)?.focus(); });
  const endRename = () => { named.current = renaming?.id ?? null; setRenaming(null); };
  /** Closing asks first when a job would be lost. */
  const requestClose = (tab: WorkspaceTabItem) => {
    const button = tabElement(tab.id);
    if (wouldLoseJob(tab) && button) setOpened({ what: 'close', tabId: tab.id, button }); else { close(); onCloseTab(tab.id); }
  };
  const busyOthers = (tab: WorkspaceTabItem) => tabs.filter((other) => other.id !== tab.id && wouldLoseJob(other)).length;
  const requestCloseOthers = (tab: WorkspaceTabItem) => {
    const button = tabElement(tab.id);
    if (busyOthers(tab) > 0 && button) setOpened({ what: 'close-others', tabId: tab.id, button }); else onCloseOtherTabs(tab.id);
  };
  // A phone's bar names the tab in front only: another tab that comes to the front ends the change of a name.
  const front = tabs.find((tab) => tab.isActive); if (phone && renaming && renaming.id !== front?.id) setRenaming(null);
  const submitRename = (event: FormEvent) => { event.preventDefault(); if (renaming) onRenameTab(renaming.id, renaming.draft); endRename(); };
  const closeInstallSteps = useCallback(() => { setInstallStepsOpen(false); appMenuRef.current?.focus(); }, []);

  const openedTab = opened && 'tabId' in opened ? tabs.find((tab) => tab.id === opened.tabId) : undefined;
  const restingTab = opened || renaming ? undefined : tabs.find((tab) => tab.id === resting?.id); const formulas = restingTab ? formulasOf?.(restingTab.id) : null;
  const at = opened ? { button: opened.button, fromKeyboard: opened.fromKeyboard, onClose: close } : null;

  const renameForm = renaming ? <form className="workspace-tab-rename" onSubmit={submitRename}>
      <input aria-label={text.workspaceTabName} autoFocus onChange={(event) => setRenaming({ id: renaming.id, draft: event.target.value })}
        onFocus={(event) => event.currentTarget.select()} onKeyDown={(event) => { if (event.key === 'Escape') endRename(); }} value={renaming.draft} />
      <button type="submit">{text.save}</button><button onClick={endRename} type="button">{text.cancel}</button>
    </form> : null;
  const buttons = <>
    <button aria-expanded={opened?.what === 'new'} aria-haspopup="menu" aria-label={text.newTab} className="workspace-tabs-button workspace-tab-add" data-testid="workspace-tab-add"
      onClick={toggle('new')} ref={addRef} type="button"><Plus aria-hidden="true" size={18} /></button>
    {/* Three lines, so it is not mistaken for the open tab's own "…" beside it (OFFLINE1 decision 20, F). */}
    <button aria-expanded={opened?.what === 'app'} aria-haspopup="menu" aria-label={text.openAppMenu} className="workspace-tabs-button workspace-tab-add-menu" data-testid="workspace-tab-add-menu"
      onClick={toggle('app')} ref={appMenuRef} type="button"><Menu aria-hidden="true" size={18} /></button>
  </>;

  return <section aria-label={text.workspaceTabs} className="workspace-tabs-shell">
    {phone ? <WorkspacePhoneBar buttons={buttons} listOpen={opened?.what === 'tabs'} onToggleList={(button, fromKeyboard) => setOpened(opened?.what === 'tabs' ? null : { what: 'tabs', button, fromKeyboard })}
      renaming={renameForm} tab={front} titleRef={titleRef} /> : <div aria-label={text.openWorkspaces} className="workspace-tabs-list" onKeyDown={walkTabs} ref={listRef} role="tablist">
      {tabs.map((tab) => <div className={`workspace-tab${tab.isActive ? ' is-active' : ''}${renaming?.id === tab.id ? ' is-renaming' : ''}`}
        data-surface-kind={tab.surfaceKind} data-tab-id={tab.id} data-testid="workspace-tab" data-workspace-kind={tab.workspaceKind} key={tab.id}
        {...watch(tab.id)} onContextMenu={(event) => { hideCard(); event.preventDefault(); setOpened({ what: 'tab', tabId: tab.id, button: event.currentTarget }); }}>
        {renaming?.id === tab.id ? renameForm : <>
          <button aria-selected={tab.isActive} className="workspace-tab-main" onClick={() => onFocusTab(tab.id)} role="tab" type="button">
            <WorkspaceIcon kind={tab.workspaceKind} /><TabTitle title={tab.title} />
            {isBusy(tab) ? <span aria-label={text.runningMeta} className="workspace-tab-busy" role="img" /> : null}
          </button>
          {tab.isActive ? <button aria-expanded={opened?.what === 'tab' && openedTab === tab} aria-haspopup="menu" aria-label={text.openActionsFor(tab.title)} className="workspace-tab-menu-button"
            data-testid="workspace-tab-menu-button" onClick={(event) => setOpened(opened?.what === 'tab' ? null : { what: 'tab', tabId: tab.id, button: event.currentTarget, fromKeyboard: event.detail === 0 })} type="button">
            <MoreHorizontal aria-hidden="true" size={15} />
          </button> : null}
          <button aria-label={text.closeTab(tab.title)} className="workspace-tab-close" onClick={() => requestClose(tab)} type="button"><X aria-hidden="true" size={14} /></button>
        </>}
      </div>)}
      <div className="workspace-tabs-end">{buttons}<div role="status" {...holdNote}>
        {closedNote ? <ClosedTabNote note={closedNote} onDismiss={onDismissClosedNote} onUndo={onUndoClose} /> : null}
      </div></div>
    </div>}

    {at && opened?.what === 'new' ? <NewTabMenu {...at} closedTabs={closedTabs} onReopenTab={onReopenTab} onEquation={onCreateBlankTab} onGraphing={onCreateGraphPageTab} onIntegration={onOpenNewIntegration} onNotebook={onCreateNotebookPageTab} /> : null}
    {at && opened?.what === 'app' ? <AppMenu {...at} onInstallSteps={() => setInstallStepsOpen(true)} onOpenAppPageTab={onOpenAppPageTab} /> : null}
    {at && opened?.what === 'tabs' ? <OpenTabsMenu {...at} closedNote={closedNote} onDismissClosedNote={onDismissClosedNote} onUndoClose={onUndoClose} formulasOf={formulasOf} onCloseOthers={requestCloseOthers} onFocusTab={onFocusTab}
      onCloseTab={(tab) => (wouldLoseJob(tab) ? requestClose(tab) : onCloseTab(tab.id))} onRename={(tab) => setRenaming({ id: tab.id, draft: tab.title })} onStop={onStopJobsInTab} tabs={tabs} /> : null}
    {at && opened?.what === 'tab' && openedTab ? <TabMenu {...at} busy={isBusy(openedTab)} key={openedTab.id} onCloseOthers={() => requestCloseOthers(openedTab)} onCloseTab={() => requestClose(openedTab)}
      onRename={() => setRenaming({ id: openedTab.id, draft: openedTab.title })} onStop={() => onStopJobsInTab(openedTab.id)} policy={openedTab.actionPolicy} title={openedTab.title} /> : null}
    {at && openedTab && (opened?.what === 'close' || opened?.what === 'close-others') ? <AnchoredMenu {...at} key={opened.what} label={text.closeWithActiveJobs} role="alertdialog">
      <strong>{opened.what === 'close' ? text.closeTabPrompt(openedTab.title) : text.closeOtherTabsAround(openedTab.title)}</strong>
      <p>{opened.what === 'close' ? text.activeWorkCloseMessage : text.otherTabsActiveWorkCloseMessage(busyOthers(openedTab))}</p>
      <div>
        <button onClick={close} type="button">{text.keepOpen}</button>
        <button onClick={() => { close(); (opened.what === 'close' ? onCloseTab : onCloseOtherTabs)(openedTab.id); }} type="button">{text.cancelJobsAndClose}</button>
      </div>
    </AnchoredMenu> : null}
    {resting && restingTab && formulas ? <WorkspaceTabCard element={resting.element} formulas={formulas} title={restingTab.title} /> : null}
    {installStepsOpen ? <InstallStepsDialog onClose={closeInstallSteps} /> : null}
  </section>;
}
