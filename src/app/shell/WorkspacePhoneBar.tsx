// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import { Fragment, type ReactNode, type RefObject } from 'react';
import { ChevronDown, Pencil, Square, X } from 'lucide-react';
import { AnchoredMenu } from '../../components/AnchoredMenu';
import { MathStatic } from '../../components/MathStatic';
import { useLanguage } from '../../lib/language/language-context';
import type { WorkspaceInstanceId } from '../runtime/workspace-instances';
import { ClosedTabNote } from './ClosedTabNote';
import { PHONE_BAR_TOOLS_ID } from './phone-bar';
import type { ClosedNote } from './useClosedNoteEnd';
import { WorkspaceIcon } from './WorkspaceIcon';
import type { OpenedAt } from './WorkspaceTabMenus';
import type { WorkspaceTabItem } from './WorkspaceTabs';

/**
 * A phone's title bar (APP-FRAME1), in place of the tab strip: the open tab's name, "+" and the app's menu. A tap on the
 * name lists the open tabs. On its side the page puts its own tools between them, so one bar is enough.
 */
export function WorkspacePhoneBar({ buttons, listOpen, onToggleList, renaming, tab, titleRef }: {
  /** "+" and the app's menu. */
  buttons: ReactNode;
  listOpen: boolean;
  onToggleList: (button: HTMLElement, fromKeyboard: boolean) => void;
  /** The name's field, while it is being changed. */
  renaming: ReactNode;
  tab: WorkspaceTabItem | undefined;
  titleRef: RefObject<HTMLButtonElement | null>;
}) {
  const text = useLanguage().strings.shell.workspaceTabs;
  return <div className="phone-bar" data-testid="phone-bar">
    {renaming ?? (tab ? <button aria-expanded={listOpen} aria-haspopup="menu" aria-label={text.openTabsOf(tab.title)} className="phone-bar-title" data-testid="phone-bar-title"
      data-workspace-kind={tab.workspaceKind} onClick={(event) => onToggleList(event.currentTarget, event.detail === 0)} ref={titleRef} type="button">
      <WorkspaceIcon kind={tab.workspaceKind} /><span>{tab.title}</span>{tab.activeJobCount > 0 ? <span className="workspace-tab-busy" /> : null}
      <ChevronDown aria-hidden="true" size={16} />
    </button> : null)}
    <div className="phone-bar-tools" id={PHONE_BAR_TOOLS_ID} />
    {buttons}
  </div>;
}

/** The open tabs with their first formula and a close button, and what can be done with the one in front. */
export function OpenTabsMenu({ button, closedNote, formulasOf, fromKeyboard, onClose, onCloseOthers, onCloseTab, onDismissClosedNote, onFocusTab, onRename, onStop, onUndoClose, tabs }: OpenedAt & {
  /** What was just closed: its row says so, with Undo, where the tab stood. */
  closedNote: ClosedNote | null;
  onDismissClosedNote: () => void;
  onUndoClose: () => void;
  formulasOf?: (tabId: WorkspaceInstanceId) => readonly string[] | null;
  onClose: () => void;
  onCloseOthers: (tab: WorkspaceTabItem) => void;
  onCloseTab: (tab: WorkspaceTabItem) => void;
  onFocusTab: (tabId: WorkspaceInstanceId) => void;
  onRename: (tab: WorkspaceTabItem) => void;
  onStop: (tabId: WorkspaceInstanceId) => void;
  tabs: readonly WorkspaceTabItem[];
}) {
  const text = useLanguage().strings.shell.workspaceTabs; const front = tabs.find((tab) => tab.isActive);
  const choose = (act: () => void) => () => { onClose(); act(); };
  const note = closedNote ? <div role="status"><ClosedTabNote inList note={closedNote} onDismiss={onDismissClosedNote} onUndo={onUndoClose} /></div> : null;
  const noteAt = closedNote ? closedNote.titles.length > 1 ? tabs.length : Math.min(closedNote.index, tabs.length) : -1;
  return <AnchoredMenu button={button} fromKeyboard={fromKeyboard} label={text.openTabs} onClose={onClose} testId="phone-tab-list">
    {tabs.map((tab, index) => {
      const formula = formulasOf?.(tab.id)?.[0];
      return <Fragment key={tab.id}>{index === noteAt ? note : null}<div className="phone-tab" data-testid="phone-tab" data-workspace-kind={tab.workspaceKind}>
        <button aria-checked={tab.isActive} onClick={choose(() => onFocusTab(tab.id))} role="menuitemradio" type="button">
          <WorkspaceIcon kind={tab.workspaceKind} /><span>{tab.title}</span>
          {tab.activeJobCount > 0 ? <span aria-label={text.runningMeta} className="workspace-tab-busy" role="img" /> : null}
          {formula ? <span aria-hidden="true" className="phone-tab-formula"><MathStatic latex={formula} normalizeDisplay={false} /></span> : null}
        </button>
        <button aria-label={text.closeTab(tab.title)} onClick={() => onCloseTab(tab)} role="menuitem" type="button"><X aria-hidden="true" size={18} /></button>
      </div></Fragment>;
    })}
    {noteAt === tabs.length ? note : null}
    {front ? <>
      <hr />
      {front.actionPolicy.canRename ? <button onClick={choose(() => onRename(front))} role="menuitem" type="button"><Pencil aria-hidden="true" size={16} /><span>{text.renameTab(front.title)}</span></button> : null}
      {front.actionPolicy.canStopJobs && front.activeJobCount > 0 ? <button onClick={choose(() => onStop(front.id))} role="menuitem" type="button"><Square aria-hidden="true" size={16} /><span>{text.stopJobsInThisTab}</span></button> : null}
      {tabs.length > 1 ? <button onClick={choose(() => onCloseOthers(front))} role="menuitem" type="button"><X aria-hidden="true" size={16} /><span>{text.closeOthers}</span></button> : null}
    </> : null}
  </AnchoredMenu>;
}
