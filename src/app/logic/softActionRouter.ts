import type { ModeId } from '../../types/calculator';
import { isCalculusMode } from '../../lib/calculus/calculus-identity';

/**
 * The calculator shell's soft-menu actions. Only the launcher, Guide and old Calculus use the shell after G1 STRIP1
 * (2026-12-04); a soft action in any other mode does nothing.
 */
type SoftActionRouterDeps = {
  actionId: string;
  isLauncherOpen: boolean;
  currentMode: ModeId;
  toggleHistoryOpen: () => void;
  clearCurrentMode: () => void;
  openSelectedLauncherEntry: () => void;
  closeLauncher: () => void;
  openSelectedGuideEntry: () => void;
  openGuideSearch: () => void;
  openGuideSymbols: () => void;
  openGuideModes: () => void;
  copyGuideExample: () => void;
  loadGuideExample: () => void;
  goBackInGuide: () => void;
  exitGuide: () => void;
  openSelectedCalculusMenuEntry: () => void;
  openCalculusGuideForScreen: () => void;
  goBackInCalculus: () => void;
  runCalculusAction: () => void;
  loadCalculusToEditor: () => void;
  openCalculusParentOrHome: () => void;
};

export function handleSoftActionWithDeps(deps: SoftActionRouterDeps) {
  if (deps.isLauncherOpen) {
    if (deps.actionId === 'open') {
      deps.openSelectedLauncherEntry();
    } else if (deps.actionId === 'cancel') {
      deps.closeLauncher();
    }
    return;
  }

  if (deps.actionId === 'history') {
    deps.toggleHistoryOpen();
    return;
  }

  if (deps.actionId === 'clear') {
    deps.clearCurrentMode();
    return;
  }

  if (deps.currentMode === 'guide') {
    if (deps.actionId === 'open') {
      deps.openSelectedGuideEntry();
      return;
    }

    if (deps.actionId === 'search') {
      deps.openGuideSearch();
      return;
    }

    if (deps.actionId === 'symbols') {
      deps.openGuideSymbols();
      return;
    }

    if (deps.actionId === 'modes') {
      deps.openGuideModes();
      return;
    }

    if (deps.actionId === 'copy') {
      deps.copyGuideExample();
      return;
    }

    if (deps.actionId === 'load') {
      deps.loadGuideExample();
      return;
    }

    if (deps.actionId === 'back') {
      deps.goBackInGuide();
      return;
    }

    if (deps.actionId === 'exit') {
      deps.exitGuide();
    }
    return;
  }

  if (isCalculusMode(deps.currentMode)) {
    if (deps.actionId === 'open') {
      deps.openSelectedCalculusMenuEntry();
      return;
    }

    if (deps.actionId === 'guide') {
      deps.openCalculusGuideForScreen();
      return;
    }

    if (deps.actionId === 'back' || deps.actionId === 'exit') {
      deps.goBackInCalculus();
      return;
    }

    if (deps.actionId === 'evaluate') {
      deps.runCalculusAction();
      return;
    }

    if (deps.actionId === 'toEditor') {
      deps.loadCalculusToEditor();
      return;
    }

    if (deps.actionId === 'menu') {
      deps.openCalculusParentOrHome();
      return;
    }

    return;
  }
}
