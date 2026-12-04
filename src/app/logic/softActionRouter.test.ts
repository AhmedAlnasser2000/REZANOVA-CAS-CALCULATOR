import { describe, expect, it, vi } from 'vitest';
import { handleSoftActionWithDeps } from './softActionRouter';

function createDeps(): Parameters<typeof handleSoftActionWithDeps>[0] {
  return {
    actionId: 'history',
    isLauncherOpen: false,
    currentMode: 'calculus',
    toggleHistoryOpen: vi.fn(),
    clearCurrentMode: vi.fn(),
    openSelectedLauncherEntry: vi.fn(),
    closeLauncher: vi.fn(),
    openSelectedGuideEntry: vi.fn(),
    openGuideSearch: vi.fn(),
    openGuideSymbols: vi.fn(),
    openGuideModes: vi.fn(),
    copyGuideExample: vi.fn(),
    loadGuideExample: vi.fn(),
    goBackInGuide: vi.fn(),
    exitGuide: vi.fn(),
    openSelectedCalculusMenuEntry: vi.fn(),
    openCalculusGuideForScreen: vi.fn(),
    goBackInCalculus: vi.fn(),
    runCalculusAction: vi.fn(),
    loadCalculusToEditor: vi.fn(),
    openCalculusParentOrHome: vi.fn(),
  };
}

describe('softActionRouter', () => {
  it('toggles history through the shared handler', () => {
    const deps = createDeps();
    handleSoftActionWithDeps(deps);
    expect(deps.toggleHistoryOpen).toHaveBeenCalledTimes(1);
  });

  it('routes Calculus soft actions', () => {
    const deps = createDeps();
    deps.actionId = 'evaluate';
    handleSoftActionWithDeps(deps);
    expect(deps.runCalculusAction).toHaveBeenCalledTimes(1);

    deps.actionId = 'back';
    handleSoftActionWithDeps(deps);
    expect(deps.goBackInCalculus).toHaveBeenCalledTimes(1);
  });

  it('routes Guide soft actions', () => {
    const deps = createDeps();
    deps.currentMode = 'guide';
    deps.actionId = 'search';
    handleSoftActionWithDeps(deps);
    expect(deps.openGuideSearch).toHaveBeenCalledTimes(1);
  });

  it.each(['calculate', 'equation', 'trigonometry', 'statistics', 'geometry', 'table', 'matrix', 'vector'] as const)(
    'does nothing for a soft action in the removed %s mode',
    (mode) => {
      const deps = createDeps();
      deps.currentMode = mode;
      deps.actionId = 'evaluate';
      handleSoftActionWithDeps(deps);
      expect(deps.runCalculusAction).not.toHaveBeenCalled();
    },
  );
});
