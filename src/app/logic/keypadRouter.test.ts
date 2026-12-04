import { describe, expect, it, vi } from 'vitest';
import { handleKeypadWithDeps } from './keypadRouter';

function createDeps(): Parameters<typeof handleKeypadWithDeps>[0] {
  return {
    button: { id: 'history', label: 'history', variant: 'utility', command: 'history' },
    isLauncherOpen: false,
    currentMode: 'calculus',
    isCalculusMenuOpen: false,
    handleLauncherDigit: vi.fn(),
    goBackInLauncher: vi.fn(),
    moveCurrentLauncherSelection: vi.fn(),
    openSelectedLauncherEntry: vi.fn(),
    openGuideDigitEntry: vi.fn(),
    openGuideSearch: vi.fn(),
    goBackInGuide: vi.fn(),
    moveCurrentGuideSelection: vi.fn(),
    executePrimaryAction: vi.fn(),
    toggleHistoryOpen: vi.fn(),
    openCalculusMenuDigitEntry: vi.fn(),
    goBackInCalculus: vi.fn(),
    moveCurrentCalculusMenuSelection: vi.fn(),
    openSelectedCalculusMenuEntry: vi.fn(),
    clearCurrentMode: vi.fn(),
    insertLatex: vi.fn(),
    deleteBackward: vi.fn(),
    moveToPreviousChar: vi.fn(),
    moveToNextChar: vi.fn(),
    openLauncher: vi.fn(),
    insertLimitPiecewiseTemplate: vi.fn(),
  };
}

describe('keypadRouter', () => {
  it('routes launcher digit through launcher handler', () => {
    const deps = createDeps();
    deps.isLauncherOpen = true;
    deps.button = { id: '2', label: '2', variant: 'digit', latex: '2' };

    handleKeypadWithDeps(deps);
    expect(deps.handleLauncherDigit).toHaveBeenCalledWith('2');
  });

  it('routes Calculus menu evaluate to open the selected entry', () => {
    const deps = createDeps();
    deps.isCalculusMenuOpen = true;
    deps.button = { id: 'evaluate', label: 'EXE', variant: 'confirm', command: 'evaluate' };

    handleKeypadWithDeps(deps);
    expect(deps.openSelectedCalculusMenuEntry).toHaveBeenCalledTimes(1);
  });

  it('routes the Limit piecewise key through the structured row editor action', () => {
    const deps = createDeps();
    deps.button = {
      id: 'limit-piecewise-template',
      label: 'Piecewise',
      variant: 'function',
      latex: '\\lim_{x\\to 0}\\begin{cases}&x<0\\\\&\\text{otherwise}\\end{cases}',
    };

    handleKeypadWithDeps(deps);

    expect(deps.insertLimitPiecewiseTemplate).toHaveBeenCalledTimes(1);
    expect(deps.insertLatex).not.toHaveBeenCalled();
  });
});
