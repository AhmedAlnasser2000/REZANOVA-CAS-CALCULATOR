import type { KeypadButton } from '../../lib/navigation/menu';
import type { ModeId } from '../../types/calculator';
import { isCalculusMode } from '../../lib/calculus/calculus-identity';

/**
 * The calculator shell's keypad. Only the launcher, Guide and old Calculus use the shell after G1 STRIP1 (2026-12-04);
 * the angle-unit key went with the angle-unit setting.
 */
type KeypadRouterDeps = {
  button: KeypadButton;
  isLauncherOpen: boolean;
  currentMode: ModeId;
  isCalculusMenuOpen: boolean;
  handleLauncherDigit: (digit: string) => void;
  goBackInLauncher: () => void;
  moveCurrentLauncherSelection: (delta: number) => void;
  openSelectedLauncherEntry: () => void;
  openGuideDigitEntry: (digit: string) => void;
  openGuideSearch: () => void;
  goBackInGuide: () => void;
  moveCurrentGuideSelection: (delta: number) => void;
  executePrimaryAction: () => void;
  toggleHistoryOpen: () => void;
  openCalculusMenuDigitEntry: (digit: string) => void;
  goBackInCalculus: () => void;
  moveCurrentCalculusMenuSelection: (delta: number) => void;
  openSelectedCalculusMenuEntry: () => void;
  clearCurrentMode: () => void;
  insertLatex: (latex: string) => void;
  insertLimitPiecewiseTemplate?: () => void;
  deleteBackward: () => void;
  moveToPreviousChar: () => void;
  moveToNextChar: () => void;
  openLauncher: () => void;
};

export function handleKeypadWithDeps(deps: KeypadRouterDeps) {
  if (deps.isLauncherOpen) {
    if (/^\d$/.test(deps.button.id)) {
      deps.handleLauncherDigit(deps.button.id);
      return;
    }

    if (deps.button.command === 'clear') {
      deps.goBackInLauncher();
      return;
    }

    if (deps.button.command === 'cursor-left') {
      deps.moveCurrentLauncherSelection(-1);
      return;
    }

    if (deps.button.command === 'cursor-right') {
      deps.moveCurrentLauncherSelection(1);
      return;
    }

    if (deps.button.command === 'evaluate') {
      deps.openSelectedLauncherEntry();
      return;
    }

    return;
  }

  if (deps.currentMode === 'guide') {
    if (/^\d$/.test(deps.button.id)) {
      deps.openGuideDigitEntry(deps.button.id);
      return;
    }

    if (deps.button.command === 'history') {
      deps.openGuideSearch();
      return;
    }

    if (deps.button.command === 'clear') {
      deps.goBackInGuide();
      return;
    }

    if (deps.button.command === 'cursor-left') {
      deps.moveCurrentGuideSelection(-1);
      return;
    }

    if (deps.button.command === 'cursor-right') {
      deps.moveCurrentGuideSelection(1);
      return;
    }

    if (deps.button.command === 'evaluate') {
      deps.executePrimaryAction();
      return;
    }
  }

  if (isCalculusMode(deps.currentMode) && deps.isCalculusMenuOpen) {
    if (/^\d$/.test(deps.button.id)) {
      deps.openCalculusMenuDigitEntry(deps.button.id);
      return;
    }

    if (deps.button.command === 'history') {
      deps.toggleHistoryOpen();
      return;
    }

    if (deps.button.command === 'clear') {
      deps.goBackInCalculus();
      return;
    }

    if (deps.button.command === 'cursor-left') {
      deps.moveCurrentCalculusMenuSelection(-1);
      return;
    }

    if (deps.button.command === 'cursor-right') {
      deps.moveCurrentCalculusMenuSelection(1);
      return;
    }

    if (deps.button.command === 'evaluate') {
      deps.openSelectedCalculusMenuEntry();
      return;
    }
  }

  if (deps.button.id === 'limit-piecewise-template' && deps.insertLimitPiecewiseTemplate) {
    deps.insertLimitPiecewiseTemplate();
    return;
  }

  if (deps.button.latex) {
    deps.insertLatex(deps.button.latex);
    return;
  }

  if (deps.button.command === 'history') deps.toggleHistoryOpen();
  if (deps.button.command === 'clear') deps.clearCurrentMode();
  if (deps.button.command === 'delete') deps.deleteBackward();
  if (deps.button.command === 'cursor-left') deps.moveToPreviousChar();
  if (deps.button.command === 'cursor-right') deps.moveToNextChar();
  if (deps.button.command === 'open-menu') deps.openLauncher();
  if (deps.button.command === 'evaluate') deps.executePrimaryAction();
}
