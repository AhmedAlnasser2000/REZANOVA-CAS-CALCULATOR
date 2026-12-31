// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

import type { UpdateFailure } from '../desktop-updates/desktop-updates';

export const DEFAULT_LANGUAGE_CODE = 'en' as const;
export const SUPPORTED_LANGUAGE_CODES = [DEFAULT_LANGUAGE_CODE] as const;

export type LanguageCode = typeof SUPPORTED_LANGUAGE_CODES[number];
export type LanguageDirection = 'ltr' | 'rtl';

export type LanguageMetadata = {
  code: LanguageCode;
  label: string;
  direction: LanguageDirection;
};

type LanguageStringFactory<Args extends readonly unknown[]> = (...args: Args) => string;

type CommonLanguageCatalog = {
  actions: {
    cancel: string;
  };
};

type ShellLanguageCatalog = {
  workspaceTabs: {
    workspaceTabs: string;
    openWorkspaces: string;
    openTabs: string;
    openTabsOf: (title: string) => string;
    /** The "+" button and the list it opens. */
    newTab: string;
    openAppMenu: string;
    appMenu: string;
    /** OFFLINE1: the Menu's entry that installs the web app (or shows Safari's steps). */
    installApp: string;
    /** SPONSOR1: the Menu's entry that opens the support page. */
    supportApp: string;
    beingRebuiltTitle: string;
    beingRebuilt: LanguageStringFactory<[count: number]>;
    workspaceTabName: string;
    save: string;
    cancel: string;
    close: string;
    rename: string;
    renameTab: (title: string) => string;
    closeOthers: string;
    closedNote: string;
    tabsClosed: (count: number) => string;
    undo: string;
    hideNote: string;
    recentlyClosed: string;
    stopJobsInThisTab: string;
    cancelJobsAndClose: string;
    keepOpen: string;
    closeWithActiveJobs: string;
    activeWorkCloseMessage: string;
    runningMeta: string;
    emptyTab: string;
    moreFormulas: LanguageStringFactory<[count: number]>;
    closeTab: LanguageStringFactory<[title: string]>;
    openActionsFor: LanguageStringFactory<[title: string]>;
    closeTabPrompt: LanguageStringFactory<[title: string]>;
    closeOtherTabsAround: LanguageStringFactory<[title: string]>;
    otherTabsActiveWorkCloseMessage: LanguageStringFactory<[count: number]>;
  };
  /** The screen shown in place of the app when it stops on an error (OFFLINE1 spec §12). */
  crash: {
    title: string;
    body: string;
    reload: string;
    tryAgain: string;
    details: string;
  };
  /** What the user is told when the page has frozen (src/lib/freeze-watch): drawn over it, or asked in a window. */
  freeze: {
    title: string;
    browserBody: string;
    desktopBody: string;
    reload: string;
    wait: string;
  };
  /** OFFLINE1: the offline web app's notice, Safari's install steps and Settings' status rows. */
  offline: {
    updateReady: string;
    reload: string;
    installStepsTitle: string;
    installStepsAppleMobile: string;
    installStepsMac: string;
    installStepsNote: string;
    close: string;
    statusTitle: string;
    readyOffline: string;
    notReadyOffline: string;
    desktopOffline: string;
    notSupported: string;
    version: LanguageStringFactory<[version: string]>;
    dataProtected: string;
    dataNotProtected: string;
    dataUnknown: string;
  };
  /** RELEASE4: the desktop app's update bar and its card in Settings. */
  desktopUpdates: {
    available: LanguageStringFactory<[version: string, current: string]>;
    update: string;
    openDownloadPage: string;
    whatsNew: string;
    skip: string;
    later: string;
    downloading: LanguageStringFactory<[version: string]>;
    cancel: string;
    installed: LanguageStringFactory<[version: string]>;
    restartNow: string;
    tryAgain: string;
    installFailed: Readonly<Record<UpdateFailure, string>>;
    title: string;
    checkAtStart: string;
    checkAtStartHint: string;
    newestVersion: string;
    notChecked: string;
    checkNow: string;
    checking: string;
    newest: LanguageStringFactory<[current: string]>;
    checkFailed: Readonly<Record<UpdateFailure, string>>;
  };
};

type SettingsLanguageCatalog = {
  title: string;
  fields: {
    uiScale: string;
    /** Shown in a browser instead of the UI-scale steps. */
    uiScaleBrowserHint: string;
    mathSize: string;
    resultSize: string;
    highContrast: string;
    detailedFacts: string;
    approximateDigits: string;
    notation: string;
    scientificFormat: string;
    powerRootStyle: string;
    flattenNestedRootsWhenSafe: string;
    language: string;
    mathNotation: string;
    historyPageNotation: string;
    outputStyle: string;
    historyEnabled: string;
    rememberTabs: string;
    saveCalculatorMemory: string;
    autosaveMode: string;
    autosaveInterval: string;
  };
  options: {
    numericNotation: {
      decimal: string;
      scientific: string;
      auto: string;
    };
    scientificStyle: {
      times10: string;
      e: string;
    };
    symbolicDisplay: {
      roots: string;
      powers: string;
      auto: string;
    };
    mathNotation: {
      rendered: string;
      plainText: string;
      latex: string;
    };
    outputStyle: {
      exact: string;
      decimal: string;
      both: string;
    };
    calculatorMemoryAutosaveMode: {
      settled: string;
      interval: string;
    };
  };
  previews: {
    previewInput: string;
    previewOutput: string;
    symbolicSummary: {
      powers: string;
      auto: string;
      flattenedRoots: string;
      nestedRoots: string;
    };
  };
  help: {
    detailedFacts: string;
    language: string;
  };
  actions: {
    resetHistory: string;
    resetCalculatorMemory: string;
    forgetClosedTabs: string;
  };
};

type HistoryLanguageCatalog = {
  title: string;
  empty: string;
  actions: {
    stop: string;
    replayCurrentTab: string;
    openInNewTab: string;
    copyResult: string;
    deleteEntry: string;
    deleteSelected: string;
    selectEntry: string;
  };
  filters: {
    search: string;
    allWorkspaces: string;
    allDates: string;
  };
  pending: {
    tabLabel: LanguageStringFactory<[label: string]>;
  };
  labels: {
    approx: string;
    details: string;
    input: string;
    result: string;
    status: string;
  };
  timeline: {
    entries: LanguageStringFactory<[count: number]>;
  };
  staleAnswer: string;
};

export type LanguageCatalog = {
  metadata: LanguageMetadata;
  common: CommonLanguageCatalog;
  shell: ShellLanguageCatalog;
  settings: SettingsLanguageCatalog;
  history: HistoryLanguageCatalog;
};
