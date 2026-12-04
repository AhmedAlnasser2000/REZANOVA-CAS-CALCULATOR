import type { ModeId } from '../../types/calculator';
import { isCalculusMode } from '../../lib/calculus/calculus-identity';

/**
 * The calculator shell's primary action (Run, or Enter in the shell's own menus). Only the launcher, Guide and old
 * Calculus use the shell after G1 STRIP1 (2026-12-04); every other mode does nothing.
 */
type PrimaryActionDeps = {
  isLauncherOpen: boolean;
  currentMode: ModeId;
  guideRouteScreen:
    | 'home'
    | 'domain'
    | 'search'
    | 'symbolLookup'
    | 'modeGuide'
    | 'article';
  isCalculusMenuOpen: boolean;
  openSelectedLauncherEntry: () => void;
  launchGuideExample: () => void;
  openSelectedGuideEntry: () => void;
  openSelectedCalculusMenuEntry: () => void;
  runCalculusAction: () => void;
};

export function executePrimaryActionWithDeps(deps: PrimaryActionDeps) {
  if (deps.isLauncherOpen) {
    deps.openSelectedLauncherEntry();
    return;
  }

  if (deps.currentMode === 'guide') {
    if (deps.guideRouteScreen === 'article') {
      deps.launchGuideExample();
    } else {
      deps.openSelectedGuideEntry();
    }
    return;
  }

  if (isCalculusMode(deps.currentMode)) {
    if (deps.isCalculusMenuOpen) {
      deps.openSelectedCalculusMenuEntry();
      return;
    }

    deps.runCalculusAction();
  }
}
