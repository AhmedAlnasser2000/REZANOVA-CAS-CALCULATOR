import type {
  CalculusScreen,
  GuideExample,
  GuideRoute,
  LauncherAppEntry,
  LauncherCategory,
  LauncherLeafId,
  LauncherState,
  ModeId,
} from '../../types/calculator';
import {
  getCalculusMenuEntryByHotkey,
  getCalculusParentScreen,
} from '../../lib/calculus/workspace/navigation';
import { isCalculusMode } from '../../lib/calculus/calculus-identity';
import type { GuideListEntry } from '../../lib/guide/navigation';
import { getGuideParentRoute } from '../../lib/guide/navigation';
import {
  getLauncherAppByHotkey,
  getLauncherCategoryByHotkey,
} from '../../lib/navigation/launcher';
import { isAnyFormTarget, isPlainFormTarget } from './appUtils';

/**
 * Window-level keys (G1 STRIP1, user decisions 2026-12-04). Pages own their keys; the window adds only:
 * - Ctrl+G (Guide) and Ctrl+, (Settings);
 * - Escape, which closes the topmost open panel and otherwise does nothing on a page;
 * - the calculator-shell launcher's own keys, and the back chains of old Calculus and the developer-only Guide shell
 *   mode, which leave with the calculator shell in OLD-CODE-REMOVAL.
 * Ctrl+K, which opens the workspace menu, lives with that menu in `WorkspaceTabs`.
 */
type WindowKeyRouterDeps = {
  event: KeyboardEvent;
  isLauncherOpen: boolean;
  launcherState: LauncherState;
  launcherCategories: LauncherCategory[];
  activeLauncherLeafId: LauncherLeafId;
  activeLauncherCategory: LauncherCategory | undefined;
  currentMode: ModeId;
  showModeTabs: boolean;
  settingsOpen: boolean;
  historyOpen: boolean;
  variablesOpen?: boolean;
  guideRoute: GuideRoute;
  guideListEntries: GuideListEntry[];
  selectedGuideExample: GuideExample | undefined;
  calculusScreen: CalculusScreen;
  isCalculusMenuOpen: boolean;
  openGuideHome: () => void;
  toggleSettingsPanel: () => void;
  goBackInLauncher: () => void;
  openSelectedLauncherEntry: () => void;
  openLauncherCategoryById: (categoryId: LauncherCategory['id'], preferredLeafId?: LauncherLeafId) => void;
  launchLauncherApp: (entry: LauncherAppEntry) => void;
  moveCurrentLauncherSelection: (delta: number) => void;
  closeSettingsPanel: () => void;
  closeHistoryPanel: () => void;
  closeVariablesPanel?: () => void;
  openGuideRoute: (route: GuideRoute) => void;
  openSelectedGuideEntry: () => void;
  openLauncher: () => void;
  openCalculusScreen: (screen: CalculusScreen) => void;
  setMode: (mode: ModeId) => void;
  moveCurrentCalculusMenuSelection: (delta: number) => void;
  openSelectedCalculusMenuEntry: () => void;
  moveCurrentGuideSelection: (delta: number) => void;
  launchGuideExample: (example: GuideExample | undefined) => void;
  executePrimaryAction: () => void;
  blurActiveEditor?: () => void;
};

export function handleWindowKeydownWithDeps(deps: WindowKeyRouterDeps) {
  const {
    event,
    isLauncherOpen,
    launcherState,
    launcherCategories,
    activeLauncherLeafId,
    activeLauncherCategory,
    currentMode,
    showModeTabs,
    settingsOpen,
    historyOpen,
    variablesOpen,
    guideRoute,
    guideListEntries,
    selectedGuideExample,
    calculusScreen,
    isCalculusMenuOpen,
    openGuideHome,
    toggleSettingsPanel,
    goBackInLauncher,
    openSelectedLauncherEntry,
    openLauncherCategoryById,
    launchLauncherApp,
    moveCurrentLauncherSelection,
    closeSettingsPanel,
    closeHistoryPanel,
    closeVariablesPanel,
    openGuideRoute,
    openSelectedGuideEntry,
    openLauncher,
    openCalculusScreen,
    setMode,
    moveCurrentCalculusMenuSelection,
    openSelectedCalculusMenuEntry,
    moveCurrentGuideSelection,
    launchGuideExample,
    executePrimaryAction,
    blurActiveEditor,
  } = deps;
  const plainFormTarget = isPlainFormTarget(event.target);

  if (event.ctrlKey && !event.shiftKey && event.key.toLowerCase() === 'g') {
    openGuideHome();
    event.preventDefault();
    return;
  }

  if (event.ctrlKey && !event.shiftKey && event.key === ',') {
    toggleSettingsPanel();
    event.preventDefault();
    return;
  }

  if (isLauncherOpen) {
    if (!plainFormTarget && event.key === 'Escape') {
      goBackInLauncher();
      event.preventDefault();
      return;
    }

    if (!plainFormTarget && event.key === 'Enter') {
      openSelectedLauncherEntry();
      event.preventDefault();
      return;
    }

    if (!plainFormTarget && /^\d$/.test(event.key)) {
      if (launcherState.level === 'root') {
        const category = getLauncherCategoryByHotkey(launcherCategories, event.key);
        if (category) {
          openLauncherCategoryById(category.id, activeLauncherLeafId);
          event.preventDefault();
        }
      } else if (activeLauncherCategory) {
        const entry = getLauncherAppByHotkey(activeLauncherCategory, event.key);
        if (entry) {
          launchLauncherApp(entry);
          event.preventDefault();
        }
      }
      return;
    }

    if (!plainFormTarget && (event.key === 'ArrowUp' || event.key === 'ArrowLeft')) {
      moveCurrentLauncherSelection(-1);
      event.preventDefault();
      return;
    }

    if (!plainFormTarget && (event.key === 'ArrowDown' || event.key === 'ArrowRight')) {
      moveCurrentLauncherSelection(1);
      event.preventDefault();
      return;
    }

    return;
  }

  if (event.key === 'Escape') {
    if (settingsOpen) {
      closeSettingsPanel();
      event.preventDefault();
      return;
    }

    if (historyOpen) {
      closeHistoryPanel();
      event.preventDefault();
      return;
    }

    if (variablesOpen) {
      closeVariablesPanel?.();
      event.preventDefault();
      return;
    }

    if (currentMode === 'guide') {
      if (isAnyFormTarget(event.target)) blurActiveEditor?.();
      const parentRoute = getGuideParentRoute(guideRoute);
      if (parentRoute) {
        openGuideRoute(parentRoute);
      } else {
        openLauncher();
      }
      event.preventDefault();
    } else if (isCalculusMode(currentMode)) {
      if (isAnyFormTarget(event.target)) blurActiveEditor?.();
      const parentScreen = getCalculusParentScreen(calculusScreen);
      if (parentScreen) {
        openCalculusScreen(parentScreen);
      } else {
        openLauncher();
      }
      event.preventDefault();
    }
    return;
  }

  if (!plainFormTarget && showModeTabs && event.ctrlKey && !event.shiftKey) {
    const modeShortcutMap: Partial<Record<string, ModeId>> = {
      6: 'guide',
      8: 'calculus',
    };
    const targetMode = modeShortcutMap[event.key];
    if (targetMode) {
      if (targetMode === 'guide') {
        openGuideRoute({ screen: 'home' });
      }
      if (isCalculusMode(targetMode)) {
        openCalculusScreen('home');
      }
      setMode(targetMode);
      event.preventDefault();
      return;
    }
  }

  if (isCalculusMode(currentMode) && isCalculusMenuOpen) {
    if (!plainFormTarget && event.key === 'Enter') {
      openSelectedCalculusMenuEntry();
      event.preventDefault();
      return;
    }

    if (!plainFormTarget && event.key === 'ArrowUp') {
      moveCurrentCalculusMenuSelection(-1);
      event.preventDefault();
      return;
    }

    if (!plainFormTarget && event.key === 'ArrowDown') {
      moveCurrentCalculusMenuSelection(1);
      event.preventDefault();
      return;
    }

    if (!plainFormTarget && /^\d$/.test(event.key)) {
      const entry = getCalculusMenuEntryByHotkey(calculusScreen, event.key);
      if (entry) {
        openCalculusScreen(entry.target);
        event.preventDefault();
      }
      return;
    }
  }

  if (
    isCalculusMode(currentMode)
    && !isCalculusMenuOpen
    && event.key === 'Enter'
  ) {
    executePrimaryAction();
    event.preventDefault();
    return;
  }

  if (currentMode === 'guide') {
    if (!plainFormTarget && guideRoute.screen !== 'article' && event.key === 'Enter') {
      openSelectedGuideEntry();
      event.preventDefault();
      return;
    }

    if (!plainFormTarget && guideRoute.screen === 'article' && event.key === 'Enter') {
      launchGuideExample(selectedGuideExample);
      event.preventDefault();
      return;
    }

    if (!plainFormTarget && event.key === 'ArrowUp') {
      moveCurrentGuideSelection(-1);
      event.preventDefault();
      return;
    }

    if (!plainFormTarget && event.key === 'ArrowDown') {
      moveCurrentGuideSelection(1);
      event.preventDefault();
      return;
    }

    if (
      !plainFormTarget
      && (guideRoute.screen === 'home' || guideRoute.screen === 'domain' || guideRoute.screen === 'modeGuide')
      && /^\d$/.test(event.key)
    ) {
      const matchedEntry = guideListEntries.find((entry) => entry.hotkey === event.key);
      if (matchedEntry) {
        openGuideRoute(matchedEntry.route);
        event.preventDefault();
      }
      return;
    }
  }
}
